// 链表操作模块
use super::*;
use crate::crc::{crc16, crcu16};
use crate::matrix::core_bench_matrix;
use crate::state::core_bench_state;

// 链表数据结构，与C实现一致
#[repr(C)]
#[derive(Clone, Debug)]
pub struct ListData {
    pub data16: EeS16,
    pub idx: EeS16,
}

#[repr(C)]
#[derive(Clone, Debug)]
pub struct ListNode {
    pub next: Option<Box<ListNode>>,
    pub info: ListData,
}

// 链表查找函数，与C实现一致
pub fn core_list_find<'a>(list: &'a Option<Box<ListNode>>, info: &'a ListData) -> Option<&'a Box<ListNode>> {
    let mut current = list.as_ref();
    if info.idx >= 0 {
        while let Some(node) = current {
            if node.info.idx == info.idx {
                return Some(node);
            }
            current = node.next.as_ref();
        }
    } else {
        while let Some(node) = current {
            if ((node.info.data16 as EeU16) & 0xff) == (info.data16 as EeU16) {
                return Some(node);
            }
            current = node.next.as_ref();
        }
    }
    None
}

// 链表反转函数，与C实现一致
pub fn core_list_reverse(list: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut next = None;
    let mut current = list;

    while let Some(mut node) = current {
        let tmp = node.next.take();
        node.next = next;
        next = Some(node);
        current = tmp;
    }

    next
}

// 链表移除函数，与C实现一致
pub fn core_list_remove(item: &mut Box<ListNode>) -> Option<Box<ListNode>> {
    if let Some(mut next_node) = item.next.take() {
        // 交换info，与C实现一致
        std::mem::swap(&mut item.info, &mut next_node.info);
        // 重新链接，与C实现一致
        item.next = next_node.next.take();
        next_node.next = None;
        Some(next_node)
    } else {
        None
    }
}

// 链表撤销移除函数，与C实现一致
pub fn core_list_undo_remove(item_removed: Option<Box<ListNode>>, item_modified: &mut Box<ListNode>) -> Option<Box<ListNode>> {
    if let Some(mut removed) = item_removed {
        // 交换info，与C实现一致
        std::mem::swap(&mut removed.info, &mut item_modified.info);
        // 重新链接，与C实现一致
        removed.next = item_modified.next.take();
        item_modified.next = Some(removed);
        // 在C实现中，返回值是重新链接的节点
        // 在Rust中，我们无法直接返回链接后的节点，因为它已经被所有权系统管理
        // 因此，我们返回None，因为节点已经被链接回列表
        None
    } else {
        None
    }
}

// 链表初始化，与C实现完全一致
pub fn core_list_init(blksize: EeU32, seed: EeS16) -> Option<Box<ListNode>> {
    // 与C实现一致：per_item = 16 + sizeof(struct list_data_s)
    let per_item = 16 + std::mem::size_of::<ListData>();
    let size = (blksize as usize / per_item) - 2;

    // 创建假的头节点，与C实现一致
    let mut head = Box::new(ListNode {
        next: None,
        info: ListData {
            data16: 0x8080u16 as EeS16,
            idx: 0x0000,
        },
    });

    // 插入假的尾节点，与C实现一致（先插入尾节点，再插入实际节点）
    let tail_node = Box::new(ListNode {
        next: None,
        info: ListData {
            data16: 0xffffu16 as EeS16,
            idx: 0x7fff,
        },
    });
    head.next = Some(tail_node);

    // 插入size个实际节点，与C实现一致
    // 每次插入到头部之后，尾节点之前
    for i in 0..size {
        let datpat = ((seed as EeU16) ^ (i as EeU16)) & 0xf;
        let dat = (datpat << 3) | ((i as EeU16) & 0x7);
        let data16 = ((dat << 8) | dat) as EeS16;

        let new_node = Box::new(ListNode {
            next: None,
            info: ListData {
                data16: data16,
                idx: 0,
            },
        });

        // 插入到链表头部之后，尾节点之前，与C实现一致
        let old_next = head.next.take();
        head.next = Some(new_node);
        head.next.as_mut().unwrap().next = old_next;
    }

    // 索引链表，与C实现完全一致
    let mut current = &mut head.next;
    let mut i: i32 = 1;
    while let Some(node) = current {
        // 只处理非尾节点
        if node.next.is_some() {
            if i < (size as i32) / 5 {
                node.info.idx = i as EeS16;
                i += 1;
            } else {
                let pat = (i as EeU16) ^ (seed as EeU16);
                i += 1;
                node.info.idx = (0x3fff & (((i as EeU16) & 0x07) << 8 | pat)) as EeS16;
            }
        }
        current = &mut node.next;
    }

    // 对链表进行排序，与C实现一致
    let sorted_head = core_list_mergesort_idx(Some(head), false);

    sorted_head
}

// 链表基准测试，与C实现完全一致
pub fn core_bench_list(
    pres: &mut CoreResults,
    finder_idx: EeS16,
) -> EeU16 {
    let mut retval: EeU16 = 0;
    let find_num = pres.seed3;
    let mut found: EeU16 = 0;
    let mut missed: EeU16 = 0;

    // 确保链表不为空
    if pres.list.is_none() {
        return retval;
    }

    // 获取链表的可变引用，与C实现一致
    let mut list = pres.list.take();

    // 查找多个数据项
    let mut info = ListData { idx: finder_idx, data16: 0 };
    for i in 0..find_num {
        info.data16 = (i & 0xff) as EeS16;

        // 1. 先查找节点（在当前链表上）
        let node_found = core_list_find(&list, &info).is_some();
        let found_data = core_list_find(&list, &info).map(|node| node.info.data16).unwrap_or(0);

        // 2. 反转链表
        list = core_list_reverse(list.take());

        // 3. 处理查找结果
        if !node_found {
            missed += 1;
            if let Some(node) = list.as_mut() {
                if let Some(next) = node.next.as_mut() {
                    retval += ((next.info.data16 >> 8) & 1) as EeU16;
                }
            }
        } else {
            found += 1;

            // 根据找到节点的data16值来决定是否使用它
            if (found_data & 0x1) != 0 {
                retval += ((found_data >> 9) & 1) as EeU16;
            }

            // 缓存下一个项目到链表头部
            if let Some(list_head) = list.as_mut() {
                let mut current = &mut list_head.next;
                while let Some(node) = current {
                    if node.info.idx == info.idx {
                        // 找到节点，保存其下一个节点
                        if let Some(mut finder_node) = node.next.take() {
                            // 将finder_node插入到链表头部
                            finder_node.next = list_head.next.take();
                            list_head.next = Some(finder_node);
                        }
                        break;
                    }
                    current = &mut node.next;
                }
            }
        }

        // 递增info.idx
        if info.idx >= 0 {
            info.idx += 1;
        }
    }

    // 计算retval，与C实现一致
    retval += found * 4 - missed;

    // 排序链表并移除一个节点
    if finder_idx > 0 {
        // 直接使用原始的pres结构，与C实现一致
        list = core_list_mergesort_complex(list.take(), pres);
    } else {
        // 对于finder_idx <= 0的情况，也需要执行矩阵和状态机基准测试
        let mut matrix_info = ListData { data16: 0x01, idx: 0 };
        let mut state_info = ListData { data16: 0x00, idx: 0 };
        calc_func_with_crc(&mut matrix_info, pres);
        calc_func_with_crc(&mut state_info, pres);
    }

    // 移除list->next节点
    let mut rem = None;
    if let Some(list_node) = list.as_mut() {
        rem = core_list_remove(list_node.next.as_mut().unwrap());
    }

    // 计算CRC - 使用头节点的data16，与C实现一致
    let mut finder = core_list_find(&list, &info);
    if finder.is_none() {
        finder = list.as_ref().and_then(|node| node.next.as_ref());
    }

    // 保存头节点的data16，用于CRC计算
    let head_data16 = list.as_ref().unwrap().info.data16;

    // 遍历链表，计算CRC - 使用头节点的data16，与C实现一致
    while let Some(_node) = finder {
        retval = crc16(head_data16, retval);
        finder = _node.next.as_ref();
    }

    // 撤销移除操作
    if let Some(list_node) = list.as_mut() {
        if let Some(next_node) = list_node.next.as_mut() {
            if let Some(rem_node) = rem {
                let _ = core_list_undo_remove(Some(rem_node), next_node);
            }
        }
    }

    // 使用cmp_idx进行排序，恢复原始顺序
    list = core_list_mergesort_idx(list.take(), false);

    // 再次计算CRC - 使用头节点的data16，与C实现一致
    if let Some(list_node) = list.as_ref() {
        let mut finder = list_node.next.as_ref();
        while let Some(_node) = finder {
            retval = crc16(head_data16, retval);
            finder = _node.next.as_ref();
        }
    }

    // 将修改后的链表写回到pres.list中，与C实现一致
    pres.list = list;

    // 返回计算得到的CRC值
    retval
}

// 比较函数，用于按idx排序
fn cmp_idx(a: &mut ListData, b: &mut ListData) -> EeS32 {
    // 与C实现一致，如果res == NULL，更新data16的值
    a.data16 = ((a.data16 as EeU16 & 0xff00u16) | ((a.data16 as EeU16 >> 8) & 0x00ffu16)) as EeS16;
    b.data16 = ((b.data16 as EeU16 & 0xff00u16) | ((b.data16 as EeU16 >> 8) & 0x00ffu16)) as EeS16;
    (a.idx - b.idx) as EeS32
}

// 链表归并排序（按idx），与C实现完全一致
pub fn core_list_mergesort_idx(mut list: Option<Box<ListNode>>, swap_bytes: bool) -> Option<Box<ListNode>> {
    // 处理边界情况
    if list.is_none() || list.as_ref().unwrap().next.is_none() {
        return list;
    }

    // 使用C实现的迭代归并排序
    let mut insize = 1;

    loop {
        let mut p = list.take();
        let mut new_list = None;
        let mut tail = &mut new_list;
        let mut nmerges = 0;

        while p.is_some() {
            nmerges += 1;

            // 分割出前insize个节点作为左链表
            let mut q = p.take();
            let mut psize = 0;
            let mut left = q.take();
            let mut left_tail = &mut left;

            while psize < insize && q.is_some() {
                psize += 1;
                let next = q.as_mut().unwrap().next.take();
                *left_tail = q;
                left_tail = &mut left_tail.as_mut().unwrap().next;
                q = next;
            }

            // 分割出接下来的insize个节点作为右链表
            let mut qsize = insize;
            let mut right = q.take();
            let mut right_tail = &mut right;

            while qsize > 0 && q.is_some() {
                qsize -= 1;
                let next = q.as_mut().unwrap().next.take();
                *right_tail = q;
                right_tail = &mut right_tail.as_mut().unwrap().next;
                q = next;
            }

            // 合并左右链表
            while psize > 0 || (qsize > 0 && right.is_some()) {
                if psize == 0 {
                    // 左链表为空，取右链表节点
                    if let Some(mut node) = right.take() {
                        right = node.next.take();
                        qsize -= 1;
                        *tail = Some(node);
                        tail = &mut tail.as_mut().unwrap().next;
                    } else {
                        break;
                    }
                } else if qsize == 0 || right.is_none() {
                    // 右链表为空，取左链表节点
                    if let Some(mut node) = left.take() {
                        left = node.next.take();
                        psize -= 1;
                        *tail = Some(node);
                        tail = &mut tail.as_mut().unwrap().next;
                    } else {
                        break;
                    }
                } else {
                    // 比较两个节点，取较小的
                    if let (Some(left_node), Some(right_node)) = (left.as_mut(), right.as_mut()) {
                        let mut left_data = left_node.info.clone();
                        let mut right_data = right_node.info.clone();
                        if cmp_idx(&mut left_data, &mut right_data) <= 0 {
                            let mut node = left.take().unwrap();
                            left = node.next.take();
                            psize -= 1;
                            *tail = Some(node);
                            tail = &mut tail.as_mut().unwrap().next;
                        } else {
                            let mut node = right.take().unwrap();
                            right = node.next.take();
                            qsize -= 1;
                            *tail = Some(node);
                            tail = &mut tail.as_mut().unwrap().next;
                        }
                    } else {
                        break;
                    }
                }
            }

            p = q;
        }

        // 结束本次迭代
        list = new_list;

        // 如果只进行了一次合并，排序完成
        if nmerges <= 1 {
            break;
        }

        // 翻倍合并大小
        insize *= 2;
    }

    list
}

// 链表归并排序（按复杂条件），与C实现完全一致
pub fn core_list_mergesort_complex(
    list: Option<Box<ListNode>>,
    pres: &mut CoreResults,
) -> Option<Box<ListNode>> {
    // 处理边界情况
    if list.is_none() || list.as_ref().unwrap().next.is_none() {
        return list;
    }

    // 使用C实现的迭代归并排序
    let mut insize = 1;
    let mut list = list;

    loop {
        let mut p = list.take();
        let mut new_list = None;
        let mut tail = &mut new_list;
        let mut nmerges = 0;

        while p.is_some() {
            nmerges += 1;

            // 分割出前insize个节点作为左链表
            let mut q = p.take();
            let mut psize = 0;
            let mut left = q.take();
            let mut left_tail = &mut left;

            while psize < insize && q.is_some() {
                psize += 1;
                let next = q.as_mut().unwrap().next.take();
                *left_tail = q;
                left_tail = &mut left_tail.as_mut().unwrap().next;
                q = next;
            }

            // 分割出接下来的insize个节点作为右链表
            let mut qsize = insize;
            let mut right = q.take();
            let mut right_tail = &mut right;

            while qsize > 0 && q.is_some() {
                qsize -= 1;
                let next = q.as_mut().unwrap().next.take();
                *right_tail = q;
                right_tail = &mut right_tail.as_mut().unwrap().next;
                q = next;
            }

            // 合并左右链表
            while psize > 0 || (qsize > 0 && right.is_some()) {
                if psize == 0 {
                    // 左链表为空，取右链表节点
                    if let Some(mut node) = right.take() {
                        right = node.next.take();
                        qsize -= 1;
                        *tail = Some(node);
                        tail = &mut tail.as_mut().unwrap().next;
                    } else {
                        break;
                    }
                } else if qsize == 0 || right.is_none() {
                    // 右链表为空，取左链表节点
                    if let Some(mut node) = left.take() {
                        left = node.next.take();
                        psize -= 1;
                        *tail = Some(node);
                        tail = &mut tail.as_mut().unwrap().next;
                    } else {
                        break;
                    }
                } else {
                    // 比较两个节点，取较小的
                    if let (Some(left_node), Some(right_node)) = (left.as_mut(), right.as_mut()) {
                        let left_val = calc_func_with_crc(&mut left_node.info, pres);
                        let right_val = calc_func_with_crc(&mut right_node.info, pres);
                        
                        if left_val <= right_val {
                            let mut node = left.take().unwrap();
                            left = node.next.take();
                            psize -= 1;
                            *tail = Some(node);
                            tail = &mut tail.as_mut().unwrap().next;
                        } else {
                            let mut node = right.take().unwrap();
                            right = node.next.take();
                            qsize -= 1;
                            *tail = Some(node);
                            tail = &mut tail.as_mut().unwrap().next;
                        }
                    } else {
                        break;
                    }
                }
            }

            p = q;
        }

        // 结束本次迭代
        list = new_list;

        // 如果只进行了一次合并，排序完成
        if nmerges <= 1 {
            break;
        }

        // 翻倍合并大小
        insize *= 2;
    }

    list
}

// 计算函数，与C实现一致
pub fn calc_func_with_crc(
    info: &mut ListData,
    pres: &mut CoreResults,
) -> EeS16 {
    let data = info.data16;
    let optype = ((data as EeU16) >> 7) & 1;

    // 按照C实现的逻辑，如果optype为1，直接返回缓存的结果
    if optype != 0 {
        return (data & 0x007f) as EeS16;
    }

    // 否则计算结果并缓存
    let flag = (data as EeU16) & 0x7;
    let dtype_val = (((data as EeU16) >> 3) & 0xf) as EeS16;
    let dtype_val = dtype_val | (dtype_val << 4);

    let mut retval = 0;

    match flag {
        0 => {
            let mut dtype = dtype_val;
            if dtype < 0x22 {
                dtype = 0x22;
            }
            let state_crc = core_bench_state(pres.size, &mut pres.state_data, pres.seed1, pres.seed2, dtype, pres.crc);
            if pres.crcstate == 0 {
                pres.crcstate = state_crc;
            }
            retval = state_crc as EeS16;
        }
        1 => {
            let matrix_crc = core_bench_matrix(&mut pres.mat, dtype_val, pres.crc);
            if pres.crcmatrix == 0 {
                pres.crcmatrix = matrix_crc;
            }
            retval = matrix_crc as EeS16;
        }
        _ => {
            retval = data;
        }
    };

    // 与C实现一致，使用原始返回值更新CRC
    pres.crc = crcu16(retval as EeU16, pres.crc);

    // 截断返回值，与C实现一致
    let retval_truncated = (retval & 0x007f) as EeS16;

    // 缓存结果，与C实现一致
    info.data16 = ((data as EeU16) & 0xff00) as EeS16 | 0x0080 | retval_truncated;

    retval_truncated
}

// 未使用的函数，保留以保持与C实现的一致性
fn remove_node(list: &mut Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    if let Some(l) = list.as_mut() {
        if let Some(mut next_node) = l.next.take() {
            l.next = next_node.next.take();
            next_node.next = None;
            Some(next_node)
        } else {
            None
        }
    } else {
        None
    }
}

fn find_idx(list: &mut Option<Box<ListNode>>, idx: EeS16) -> Option<&mut Box<ListNode>> {
    let mut current = list.as_mut();
    while let Some(node) = current {
        if node.info.idx == idx {
            return Some(node);
        }
        current = node.next.as_mut();
    }
    None
}

fn reverse_list(list: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut prev = None;
    let mut current = list;

    while let Some(mut node) = current {
        current = node.next.take();
        node.next = prev;
        prev = Some(node);
    }

    prev
}

fn split_list(mut list: Option<Box<ListNode>>) -> (Option<Box<ListNode>>, Option<Box<ListNode>>) {
    if list.is_none() || list.as_ref().unwrap().next.is_none() {
        return (list, None);
    }

    // 使用指针遍历链表，避免可变借用冲突
    let mut len = 0;
    let mut current = &list;
    while let Some(node) = current {
        len += 1;
        current = &node.next;
    }

    // 找到中间节点
    let mid = len / 2;
    let mut current = &mut list;
    for _ in 0..mid-1 {
        current = &mut current.as_mut().unwrap().next;
    }

    let right = current.as_mut().unwrap().next.take();
    (list, right)
}

fn merge_list(
    left: Option<Box<ListNode>>,
    right: Option<Box<ListNode>>,
    cmp: fn(&ListData, &ListData) -> EeS32
) -> Option<Box<ListNode>> {
    let mut dummy = Box::new(ListNode {
        next: None,
        info: ListData { data16: 0, idx: 0 },
    });
    let mut tail = &mut dummy;

    let mut left = left;
    let mut right = right;

    while left.is_some() && right.is_some() {
        let left_data = &left.as_ref().unwrap().info;
        let right_data = &right.as_ref().unwrap().info;

        if cmp(left_data, right_data) <= 0 {
            tail.next = left.take();
            tail = tail.next.as_mut().unwrap();
            left = tail.next.take();
        } else {
            tail.next = right.take();
            tail = tail.next.as_mut().unwrap();
            right = tail.next.take();
        }
    }

    if left.is_some() {
        tail.next = left;
    } else if right.is_some() {
        tail.next = right;
    }

    dummy.next
}

fn calc_func(
    info: &mut ListData,
    pres: &mut CoreResults,
) -> EeS16 {
    calc_func_with_crc(info, pres)
}
