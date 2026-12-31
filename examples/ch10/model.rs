// Two representations of a queue of page counts, and two candidate models.
use std::collections::VecDeque;

#[derive(Default)]
struct ListQueue {
    items: VecDeque<u32>,
}

#[derive(Default)]
struct TwoStackQueue {
    back: Vec<u32>,
    front: Vec<u32>,
}

trait Queue {
    fn push(&mut self, x: u32);
    fn pop(&mut self) -> Option<u32>;
    fn as_list(&self) -> Vec<u32>;
}

impl Queue for ListQueue {
    fn push(&mut self, x: u32) {
        self.items.push_back(x);
    }
    fn pop(&mut self) -> Option<u32> {
        self.items.pop_front()
    }
    fn as_list(&self) -> Vec<u32> {
        self.items.iter().copied().collect()
    }
}

impl Queue for TwoStackQueue {
    fn push(&mut self, x: u32) {
        self.back.push(x);
    }
    fn pop(&mut self) -> Option<u32> {
        if self.front.is_empty() {
            while let Some(x) = self.back.pop() {
                self.front.push(x);
            }
        }
        self.front.pop()
    }
    fn as_list(&self) -> Vec<u32> {
        self.front.iter().rev().chain(&self.back).copied().collect()
    }
}

fn run(queue: &mut impl Queue) -> (u32, Vec<u32>) {
    for x in [3, 12, 5] {
        queue.push(x);
    }
    let first = queue.pop().expect("three jobs were pushed");
    queue.push(1);
    (first, queue.as_list())
}

fn main() {
    println!("list      : {:?}", run(&mut ListQueue::default()));
    println!("two stacks: {:?}", run(&mut TwoStackQueue::default()));

    let mut q = TwoStackQueue::default();
    for x in [3, 12, 5] {
        q.push(x);
    }
    q.pop();
    println!("its fields: front {:?} back {:?}", q.front, q.back);

    // A model that keeps only the total cannot tell these apart.
    let (mut a, mut b) = (ListQueue::default(), ListQueue::default());
    for x in [3, 12] {
        a.push(x);
    }
    for x in [12, 3] {
        b.push(x);
    }
    let same = a.as_list().iter().sum::<u32>() == b.as_list().iter().sum::<u32>();
    let (next_a, next_b) = (a.pop().unwrap(), b.pop().unwrap());
    println!("same total: {same} - next job: {next_a} vs {next_b}");
}
