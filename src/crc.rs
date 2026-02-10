// CRC计算模块
use super::*;

// 已知的CRC值
pub static LIST_KNOWN_CRC: [EeU16; 5] = [0xd4b0, 0x3340, 0x6a79, 0xe714, 0xe3c1];
pub static MATRIX_KNOWN_CRC: [EeU16; 5] = [0xbe52, 0x1199, 0x5608, 0x1fd7, 0x0747];
pub static STATE_KNOWN_CRC: [EeU16; 5] = [0x5e47, 0x39bf, 0xe5a4, 0x8e3a, 0x8d84];

// CRC计算函数，与C版本完全一致
pub fn crcu8(data: EeU8, mut crc: EeU16) -> EeU16 {
    let mut data = data;
    for _ in 0..8 {
        let x16 = ((data & 1) as EeU8) ^ ((crc & 1) as EeU8);
        data >>= 1;

        let mut carry = 0;
        if x16 == 1 {
            crc ^= 0x4002;
            carry = 1;
        } else {
            carry = 0;
        }

        crc >>= 1;
        if carry == 1 {
            crc |= 0x8000;
        } else {
            crc &= 0x7fff;
        }
    }
    crc
}

pub fn crc16(newval: EeS16, crc: EeU16) -> EeU16 {
    crcu16(newval as EeU16, crc)
}

pub fn crcu16(newval: EeU16, crc: EeU16) -> EeU16 {
    let mut crc = crc;
    crc = crcu8((newval) as EeU8, crc);
    crc = crcu8(((newval) >> 8) as EeU8, crc);
    crc
}

pub fn crcu32(newval: EeU32, crc: EeU16) -> EeU16 {
    let mut crc = crc;
    crc = crc16(newval as EeS16, crc);
    crc = crc16((newval >> 16) as EeS16, crc);
    crc
}
