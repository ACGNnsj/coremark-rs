// 状态机操作模块
use super::*;
use crate::crc::crcu32;

// 状态机枚举，与C实现一致
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CoreState {
    CORE_START = 0,
    CORE_INVALID,
    CORE_S1,
    CORE_S2,
    CORE_INT,
    CORE_FLOAT,
    CORE_EXPONENT,
    CORE_SCIENTIFIC,
}

// 状态数量常量
const NUM_CORE_STATES: usize = 8;

// 状态机初始化
pub fn core_init_state(size: EeU32, mut seed: EeS16) -> Vec<EeU8> {
    let mut data = vec![0; size as usize];
    let mut total: usize = 0;
    let mut next: usize = 0;
    let mut size = size as usize;

    // 默认初始化模式
    let intpat: [&[u8]; 4] = [
        b"5012", b"1234", b"-874", b"+122"
    ];
    let floatpat: [&[u8]; 4] = [
        b"35.54400", b".1234500", b"-110.700", b"+0.64400"
    ];
    let scipat: [&[u8]; 4] = [
        b"5.500e+3", b"-.123e-2", b"-87e+832", b"+0.6e-12"
    ];
    let errpat: [&[u8]; 4] = [
        b"T0.3e-1F", b"-T.T++Tq", b"1T3.4e4z", b"34.0e-T^"
    ];

    size -= 1;
    next = 0;
    let mut buf = intpat[0]; // 初始化buf，确保它在所有情况下都有值

    while (total + next + 1) < size {
        if next > 0 {
            for i in 0..next {
                data[total + i] = buf[i];
            }
            data[total + next] = b',';
            total += next + 1;
        }
        seed += 1;

        // 与C实现一致，在设置next的同时选择buf
        match seed & 0x7 {
            0 | 1 | 2 => {
                buf = intpat[((seed >> 3) & 0x3) as usize];
                next = 4;
            },
            3 | 4 => {
                buf = floatpat[((seed >> 3) & 0x3) as usize];
                next = 8;
            },
            5 | 6 => {
                buf = scipat[((seed >> 3) & 0x3) as usize];
                next = 8;
            },
            _ => {
                buf = errpat[((seed >> 3) & 0x3) as usize];
                next = 8;
            },
        };
    }

    size += 1;
    while total < size {
        data[total] = 0;
        total += 1;
    }

    data
}

// 状态机基准测试，与C实现一致
pub fn core_bench_state(blksize: EeU32, data: &mut Vec<EeU8>, seed1: EeS16, seed2: EeS16, step: EeS16, crc: EeU16) -> EeU16 {
    use CoreState::*;

    let mut state_crc = crc;
    let mut final_counts = [0u32; NUM_CORE_STATES];
    let mut track_counts = [0u32; NUM_CORE_STATES];

    // 初始化计数数组，与C实现一致
    for i in 0..NUM_CORE_STATES {
        final_counts[i] = 0;
        track_counts[i] = 0;
    }

    // 第一次运行状态机，与C实现一致
    let mut p = 0;
    while p < data.len() && data[p] != 0 {
        let fstate = core_state_transition(&data, &mut p, &mut track_counts);
        final_counts[fstate as usize] += 1;
    }

    // 插入干扰数据，与C实现一致
    let mut p = 0;
    while p < blksize as usize {
        if p < data.len() && data[p] != b',' {
            data[p] ^= seed1 as EeU8;
        }
        p += step as usize;
    }

    // 第二次运行状态机，与C实现一致
    let mut p = 0;
    while p < data.len() && data[p] != 0 {
        let fstate = core_state_transition(&data, &mut p, &mut track_counts);
        final_counts[fstate as usize] += 1;
    }

    // 撤销干扰数据，与C实现一致
    let mut p = 0;
    while p < blksize as usize {
        if p < data.len() && data[p] != b',' {
            data[p] ^= seed2 as EeU8;
        }
        p += step as usize;
    }

    // 计算CRC，使用crcu32，与C实现一致
    for i in 0..NUM_CORE_STATES {
        state_crc = crcu32(final_counts[i], state_crc);
        state_crc = crcu32(track_counts[i], state_crc);
    }

    // 直接返回计算得到的crc值，与C实现一致
    state_crc
}

// 检查字符是否为数字，与C实现一致
fn ee_isdigit(c: EeU8) -> bool {
    c >= b'0' && c <= b'9'
}

// 状态转换函数，与C实现完全一致
pub fn core_state_transition(data: &[EeU8], p: &mut usize, transition_count: &mut [u32; NUM_CORE_STATES]) -> CoreState {
    use CoreState::*;

    let mut state = CORE_START;
    let mut str = *p;

    // 与C实现一致的状态转换逻辑
    while str < data.len() && data[str] != 0 && state != CORE_INVALID {
        let next_symbol = data[str];

        // 检查是否遇到逗号（结束标记），与C实现一致
        if next_symbol == b',' {
            str += 1;
            break;
        }

        // 逐行对照C代码实现状态转换逻辑
        match state {
            CORE_START => {
                if ee_isdigit(next_symbol) {
                    state = CORE_INT;
                } else if next_symbol == b'+' || next_symbol == b'-' {
                    state = CORE_S1;
                } else if next_symbol == b'.' {
                    state = CORE_FLOAT;
                } else {
                    state = CORE_INVALID;
                    transition_count[CORE_INVALID as usize] += 1;
                }
                transition_count[CORE_START as usize] += 1;
            },
            CORE_S1 => {
                if ee_isdigit(next_symbol) {
                    state = CORE_INT;
                    transition_count[CORE_S1 as usize] += 1;
                } else if next_symbol == b'.' {
                    state = CORE_FLOAT;
                    transition_count[CORE_S1 as usize] += 1;
                } else {
                    state = CORE_INVALID;
                    transition_count[CORE_S1 as usize] += 1;
                }
            },
            CORE_INT => {
                if next_symbol == b'.' {
                    state = CORE_FLOAT;
                    transition_count[CORE_INT as usize] += 1;
                } else if !ee_isdigit(next_symbol) {
                    state = CORE_INVALID;
                    transition_count[CORE_INT as usize] += 1;
                }
            },
            CORE_FLOAT => {
                if next_symbol == b'e' || next_symbol == b'E' {
                    state = CORE_S2;
                    transition_count[CORE_FLOAT as usize] += 1;
                } else if !ee_isdigit(next_symbol) {
                    state = CORE_INVALID;
                    transition_count[CORE_FLOAT as usize] += 1;
                }
            },
            CORE_S2 => {
                if next_symbol == b'+' || next_symbol == b'-' {
                    state = CORE_EXPONENT;
                    transition_count[CORE_S2 as usize] += 1;
                } else {
                    state = CORE_INVALID;
                    transition_count[CORE_S2 as usize] += 1;
                }
            },
            CORE_EXPONENT => {
                if ee_isdigit(next_symbol) {
                    state = CORE_SCIENTIFIC;
                    transition_count[CORE_EXPONENT as usize] += 1;
                } else {
                    state = CORE_INVALID;
                    transition_count[CORE_EXPONENT as usize] += 1;
                }
            },
            CORE_SCIENTIFIC => {
                if !ee_isdigit(next_symbol) {
                    state = CORE_INVALID;
                    transition_count[CORE_INVALID as usize] += 1;
                }
                // 与C实现一致，CORE_SCIENTIFIC状态没有递增计数的逻辑
            },
            _ => {
                // 已经是无效状态，继续处理直到遇到逗号，与C实现一致
            }
        };

        // 无论state是否为CORE_INVALID，都会递增指针，与C实现一致
        str += 1;
    }

    *p = str;

    state
}
