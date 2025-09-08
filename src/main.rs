use std::fmt::Debug;

#[derive(Debug)]
pub struct Queue<T> {
    data: Vec<T>,
}

impl<T> Queue<T> {
    /// 创建一个队列
    pub fn new() -> Self {
        Queue { data: Vec::new() }
    }

    /// 入队: 在队尾添加元素
    pub fn enqueue(&mut self, item: T) {
        self.data.push(item);
    }

    /// 出队: 从队首移除并返回元素
    pub fn dequeue(&mut self) -> Option<T> {
        if self.is_empty() {
            None
        } else {
            Some(self.data.remove(0)) // 移除第一个元素
        }
    }

    /// 查看队首元素 （不出队）
    pub fn peek(&self) -> Option<&T> {
        self.data.first()
    }

    /// 判断队列是否为空
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// 获取队列大小
    pub fn size(&self) -> usize {
        self.data.len()
    }
}

fn main() {
    let mut queue: Queue<i32> = Queue::new();
    
    // 测试入队
    queue.enqueue(1);
    queue.enqueue(2);
    queue.enqueue(3);
    
    println!("队列: {:?}", queue);
    println!("队列大小: {}", queue.size());
    
    // 测试查看队首元素
    if let Some(front) = queue.peek() {
        println!("队首元素: {}", front);
    }
    
    // 测试出队
    while let Some(item) = queue.dequeue() {
        println!("出队元素: {}", item);
    }
    
    println!("队列是否为空: {}", queue.is_empty());
}
