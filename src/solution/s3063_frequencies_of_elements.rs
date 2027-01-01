use std::collections::HashMap;

pub struct Solution {}

// Definition for singly-linked list.
// #[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}
impl Solution {
    pub fn frequencies_of_elements(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut counts: HashMap<i32, i32> = HashMap::new();
        let mut cur = head.as_deref();

        while let Some(node) = cur {
            *counts.entry(node.val).or_insert(0) += 1;
            cur = node.next.as_deref();
        }

        let mut dummy = ListNode::new(-1);
        let mut tail = &mut dummy;

        for freq in counts.into_values() {
            tail.next = Some(Box::new(ListNode::new(freq)));
            tail = tail.next.as_deref_mut().unwrap();
        }

        dummy.next
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn to_list(vals: &[i32]) -> Option<Box<ListNode>> {
        let mut head = None;
        for &v in vals.iter().rev() {
            head = Some(Box::new(ListNode { val: v, next: head }));
        }
        head
    }

    fn to_vec(mut head: Option<Box<ListNode>>) -> Vec<i32> {
        let mut res = Vec::new();
        while let Some(node) = head {
            res.push(node.val);
            head = node.next;
        }
        res
    }
    #[test]
    fn test_1() {
        let input = to_list(&[1, 1, 2, 1, 2, 3]);
        let mut output = to_vec(Solution::frequencies_of_elements(input));
        output.sort(); // HashMap iteration order is non-deterministic
        assert_eq!(output, vec![1, 2, 3]);
    }
}
