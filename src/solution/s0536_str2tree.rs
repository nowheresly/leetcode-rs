pub struct Solution {}

// Definition for a binary tree node.
#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}
use std::cell::RefCell;
use std::rc::Rc;
impl Solution {
    pub fn str2tree(s: String) -> Option<Rc<RefCell<TreeNode>>> {
        if s.is_empty() {
            return None;
        }
        let mut idx = 0;
        bloop(s.as_bytes(), &mut idx)
    }
}

fn bloop(s: &[u8], index: &mut usize) -> Option<Rc<RefCell<TreeNode>>> {
    let number = read_number(&s, index);
    let mut t = TreeNode::new(number);

    if *index >= s.len() {
        return Some(Rc::new(RefCell::new(t)));
    }

    if s[*index] == b')' {
        *index += 1;
        return Some(Rc::new(RefCell::new(t)));
    }

    if s[*index] == b'(' {
        *index += 1;
        t.left = bloop(s, index);
    }

    if *index < s.len() && s[*index] == b'(' {
        *index += 1;
        t.right = bloop(s, index);
    }

    *index += 1;
    Some(Rc::new(RefCell::new(t)))
}

fn read_number(s: &[u8], idx: &mut usize) -> i32 {
    let start = *idx;
    while *idx < s.len() && s[*idx] != b'(' && s[*idx] != b')' {
        *idx += 1;
    }
    std::str::from_utf8(&s[start..*idx])
        .unwrap()
        .parse::<i32>()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    // Converts a binary tree into a level-order Vec<i32>
    fn to_level_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        let mut result = Vec::new();
        let mut queue = VecDeque::new();

        if let Some(node) = root {
            queue.push_back(node);
        }

        while let Some(node) = queue.pop_front() {
            let borrowed = node.borrow();
            result.push(borrowed.val);
            if let Some(left) = borrowed.left.clone() {
                queue.push_back(left);
            }
            if let Some(right) = borrowed.right.clone() {
                queue.push_back(right);
            }
        }

        result
    }
    #[test]
    fn test_1() {
        let s = "4(2(3)(1))(6(5))".to_string();
        let tree = Solution::str2tree(s);
        assert_eq!(vec![4, 2, 6, 3, 1, 5], to_level_order(tree));
    }
}
