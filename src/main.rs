use std::collections::HashMap;
use std::io;

fn main() {
    let list: Vec<String> = io::stdin()
        .lines()
        .map(|line| line.unwrap())
        .collect();

    let mut counts = HashMap::new();

    for item in &list {
        *counts.entry(item).or_insert(0) += 1;
    }

    let mut pairs: Vec<(&String, i32)> = counts.into_iter().collect();

    quick_sort(&mut pairs);

    let top = print_and_multiply("top 3", &pairs[..3]);
    let bottom = print_and_multiply("bottom 3", &pairs[pairs.len() - 3..]);

    println!("top answer: {}, bottom answer: {}", top, bottom);
}

fn quick_sort(list: &mut [(&String, i32)]) {
    if list.len() < 2 {
        return;
    }

    let mut pivot_index = list.len() - 1;
    let mut store = 0;

    for next_index in 0..list.len() - 1 {
        if list[next_index].1 >= list[pivot_index].1 {
            swap(list, next_index, store);
            store = store + 1;
        }
    }
    
    swap(list, pivot_index, store);
    pivot_index = store;
    
    quick_sort(&mut list[..pivot_index]);
    quick_sort(&mut list[pivot_index + 1..]);
}

fn swap(list: &mut [(&String, i32)], first_index: usize, second_index: usize) {
    let first_value = list[first_index];
    list[first_index] = list[second_index];
    list[second_index] = first_value;
}

fn print_and_multiply(label: &str, pairs: &[(&String, i32)]) -> i64 {
    println!("{}:", label);
    let mut answer: i64 = 1;
    for (num, count) in pairs {
        println!("{}: {}", num, count);
        answer = answer * num.parse::<i64>().unwrap();
    }
    answer
}
