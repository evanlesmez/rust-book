pub fn median(numbers: &[i32]) -> f64 {
    let mut nums = numbers.to_vec();
    nums.sort();
    let len = nums.len();
    if len % 2 == 1 {
        return nums[len / 2] as f64;
    } else {
        let sum = nums[(len / 2) - 1] + nums[len / 2];
        sum as f64 / 2.0
    }
}

use std::collections::HashMap;
pub fn mode(numbers: &[i32]) -> Vec<&i32> {
    let mut num_counts = HashMap::new();
    for n in numbers {
        let count = num_counts.entry(n).or_insert(0);
        *count += 1;
    }
    let max = num_counts.values().max().copied().unwrap_or(0);
    let mut modes = Vec::new();
    for (num, count) in num_counts {
        if count == max {
            modes.push(num);
        }
    }
    modes
}
