use std::collections::VecDeque;

pub struct Data {
    data: VecDeque<i32>
}

impl Data {
    pub fn new() -> Self {
        Self {
            data: VecDeque::new(),
        }
    }
}

impl Data {
    pub fn add_data(&mut self, data: Vec<i32>) {
        data.iter().for_each(|d| self.data.push_back(*d))
    }
    pub fn next_datum(&mut self) -> Option<i32> {
        self.data.pop_front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_data_next_datum_test() {
        let mut data = Data::new();

        data.add_data(vec![1,2,3,-4,-5,0]);

        assert_eq!(Some(1), data.next_datum());
        assert_eq!(Some(2), data.next_datum());
        assert_eq!(Some(3), data.next_datum());
        assert_eq!(Some(-4), data.next_datum());
        assert_eq!(Some(-5), data.next_datum());
        assert_eq!(Some(0), data.next_datum());
        assert_eq!(None, data.next_datum());
    }
}