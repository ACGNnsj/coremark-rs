// CoreMark Rust implementation
// 公共类型定义

// 数据类型定义
pub type EeU8 = u8;
pub type EeU16 = u16;
pub type EeU32 = u32;
pub type EeS16 = i16;
pub type EeS32 = i32;
pub type OpCount = u64;

// 算法ID常量
pub const ID_LIST: EeU32 = 1 << 0;
pub const ID_MATRIX: EeU32 = 1 << 1;
pub const ID_STATE: EeU32 = 1 << 2;
pub const ALL_ALGORITHMS_MASK: EeU32 = ID_LIST | ID_MATRIX | ID_STATE;
pub const NUM_ALGORITHMS: EeU32 = 3;

// 配置常量
pub const TOTAL_DATA_SIZE: usize = 2000; // 2000/3≈666，与C版本匹配
pub const MULTITHREAD: usize = 1;

// 导出各个模块
pub mod crc;
pub mod list;
pub mod matrix;
pub mod state;

// 从模块中导入类型
use list::{ListData, ListNode};
use matrix::{MatParams, MatDat, MatRes};

// 结果结构体
#[derive(Clone)]
pub struct CoreResults {
    // 输入
    pub seed1: EeS16,
    pub seed2: EeS16,
    pub seed3: EeS16,
    pub size: EeU32,
    pub iterations: EeU32,
    pub execs: EeU32,
    pub list: Option<Box<ListNode>>,
    pub mat: MatParams,
    pub state_data: Vec<EeU8>,
    // 输出
    pub crc: EeU16,
    pub crclist: EeU16,
    pub crcmatrix: EeU16,
    pub crcstate: EeU16,
    pub err: EeS16,
    // 操作计数器
    pub list_ops: OpCount,
    pub matrix_ops: OpCount,
    pub state_ops: OpCount,
}
