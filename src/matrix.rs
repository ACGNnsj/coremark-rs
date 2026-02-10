// 矩阵操作模块
use super::*;
use crate::crc::crc16;

// 矩阵数据结构
pub type MatDat = EeS16;
pub type MatRes = EeS32;

#[repr(C)]
#[derive(Clone)]
pub struct MatParams {
    pub n: EeS32,
    pub a: Vec<MatDat>,
    pub b: Vec<MatDat>,
    pub c: Vec<MatRes>,
}

// 矩阵测试函数，与C实现完全一致
fn matrix_test(n: EeU32, c: &mut Vec<MatRes>, a: &mut Vec<MatDat>, b: &Vec<MatDat>, val: MatDat) -> EeS16 {
    let mut crc = 0;
    let clipval = matrix_big(val);

    // 1. matrix_add_const - 给矩阵A添加一个常量值，与C实现一致
    matrix_add_const(n, a, val);

    // 2. matrix_mul_const - 矩阵A乘以一个常量，与C实现一致
    matrix_mul_const(n, c, a, val);
    let sum = matrix_sum(n, c, clipval);
    crc = crc16(sum, crc);

    // 3. matrix_mul_vect - 矩阵A乘以向量B，与C实现一致
    matrix_mul_vect(n, c, a, b);
    let sum = matrix_sum(n, c, clipval);
    crc = crc16(sum, crc);

    // 4. matrix_mul_matrix - 矩阵A乘以矩阵B，与C实现一致
    matrix_mul_matrix(n, c, a, b);
    let sum = matrix_sum(n, c, clipval);
    crc = crc16(sum, crc);

    // 5. matrix_mul_matrix_bitextract - 矩阵A乘以矩阵B，并提取一些位，与C实现一致
    matrix_mul_matrix_bitextract(n, c, a, b);
    let sum = matrix_sum(n, c, clipval);
    crc = crc16(sum, crc);

    // 6. matrix_add_const - 再次给矩阵A添加一个常量值（恢复原始值），与C实现一致
    matrix_add_const(n, a, -val);

    crc as EeS16
}

// 矩阵基准测试
pub fn core_bench_matrix(mat: &mut MatParams, seed: EeS16, crc: EeU16) -> EeU16 {
    let n = mat.n as EeU32;
    let val = seed as MatDat;

    // 调用matrix_test函数一次，与C实现一致
    let test_result = matrix_test(n, &mut mat.c, &mut mat.a, &mat.b, val);

    // 计算CRC，与C实现一致
    crc16(test_result, crc)
}

fn matrix_add_const(n: EeU32, a: &mut Vec<MatDat>, val: MatDat) {
    for i in 0..n {
        for j in 0..n {
            let idx = (i * n + j) as usize;
            a[idx] += val;
        }
    }
}

fn matrix_mul_const(n: EeU32, c: &mut Vec<MatRes>, a: &Vec<MatDat>, val: MatDat) {
    for i in 0..n {
        for j in 0..n {
            let idx = (i * n + j) as usize;
            c[idx] = a[idx] as MatRes * val as MatRes;
        }
    }
}

fn matrix_mul_vect(n: EeU32, c: &mut Vec<MatRes>, a: &Vec<MatDat>, b: &Vec<MatDat>) {
    for i in 0..n {
        c[i as usize] = 0;
        for j in 0..n {
            let a_idx = (i * n + j) as usize;
            let b_idx = j as usize;
            c[i as usize] += a[a_idx] as MatRes * b[b_idx] as MatRes;
        }
    }
}

fn matrix_mul_matrix(n: EeU32, c: &mut Vec<MatRes>, a: &Vec<MatDat>, b: &Vec<MatDat>) {
    for i in 0..n {
        for j in 0..n {
            let c_idx = (i * n + j) as usize;
            c[c_idx] = 0;
            for k in 0..n {
                let a_idx = (i * n + k) as usize;
                let b_idx = (k * n + j) as usize;
                c[c_idx] += a[a_idx] as MatRes * b[b_idx] as MatRes;
            }
        }
    }
}

fn matrix_mul_matrix_bitextract(n: EeU32, c: &mut Vec<MatRes>, a: &Vec<MatDat>, b: &Vec<MatDat>) {
    for i in 0..n {
        for j in 0..n {
            let c_idx = (i * n + j) as usize;
            c[c_idx] = 0;
            for k in 0..n {
                let a_idx = (i * n + k) as usize;
                let b_idx = (k * n + j) as usize;
                let tmp = a[a_idx] as MatRes * b[b_idx] as MatRes;
                c[c_idx] += bit_extract(tmp, 2, 4) * bit_extract(tmp, 5, 7);
            }
        }
    }
}

fn bit_extract(x: MatRes, from: u32, to: u32) -> MatRes {
    // C代码：#define bit_extract(x, from, to) (((x) >> (from)) & (~(0xffffffff << (to))))
    // 正确实现：使用32位无符号整数左移后取反得到掩码
    let mask = !(0xffffffffu32 << to);
    let x_unsigned = x as u32;
    let shifted = x_unsigned >> from;
    let masked = shifted & mask;
    masked as MatRes
}

fn matrix_sum(n: EeU32, c: &Vec<MatRes>, clipval: MatDat) -> EeS16 {
    let mut tmp: MatRes = 0;
    let mut prev: MatRes = 0;
    let mut cur: MatRes = 0;
    let mut ret: EeS16 = 0;

    for i in 0..n {
        for j in 0..n {
            let idx = (i * n + j) as usize;
            cur = c[idx];
            // 直接使用加法，允许整数溢出，与C实现一致
            tmp = tmp + cur;

            if tmp > clipval as MatRes {
                ret += 10;
                tmp = 0;
            } else {
                ret += if cur > prev { 1 } else { 0 };
            }
            prev = cur;
        }
    }

    ret
}

// 矩阵初始化
pub fn core_init_matrix(blksize: EeU32, seed: EeS16) -> MatParams {
    let mut i: EeU32 = 0;
    let mut j: EeU32 = 0;
    let mut seed = if seed == 0 { 1 } else { seed };

    // 计算矩阵大小，与C实现一致
    while j < blksize {
        i += 1;
        j = i * i * 2 * 4;
    }
    let n = i - 1;
    let matrix_size = (n * n) as usize;

    let mut a = vec![0; matrix_size];
    let mut b = vec![0; matrix_size];
    let c = vec![0; matrix_size];

    // 初始化矩阵A和B，与C实现一致
    let mut order: EeS16 = 1;
    for i_idx in 0..n {
        for j_idx in 0..n {
            let idx = (i_idx * n + j_idx) as usize;

            seed = ((order as EeS32 * seed as EeS32) % 65536) as EeS16;
            // 先计算32位的和，再转换为16位，与C实现一致
            let val32 = (seed as EeS32) + (order as EeS32);
            let mut val = val32 as EeS16;
            val = matrix_clip(val, false);
            b[idx] = val as MatDat;

            // 先计算32位的和，再转换为16位，与C实现一致
            let val32 = (val as EeS32) + (order as EeS32);
            val = val32 as EeS16;
            val = matrix_clip(val, true);
            a[idx] = val as MatDat;

            order += 1;
        }
    }

    MatParams {
        n: n as EeS32,
        a,
        b,
        c,
    }
}

// 矩阵相关辅助函数
fn matrix_test_next(x: EeS16) -> EeS16 {
    x + 1
}

fn matrix_clip(x: EeS16, y: bool) -> EeS16 {
    if y {
        (x as EeU16 & 0x0ff) as EeS16
    } else {
        (x as EeU16 & 0x0ffff) as EeS16
    }
}

fn matrix_big(x: EeS16) -> EeS16 {
    (0xf000 | (x as EeU16)) as EeS16
}
