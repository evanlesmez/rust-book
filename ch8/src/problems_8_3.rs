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

use std::fmt::Write;
pub fn pig_latin(msg: &str) -> String {
    let mut s = String::new();
    for word in msg.split_whitespace() {
        let mut chars = word.chars();
        let first = chars.next().unwrap();
        let rest = chars.as_str();
        if matches!(first, 'a' | 'e' | 'i' | 'o' | 'u') {
            s.write_fmt(format_args!("{word}-hay")).unwrap();
            //could do multiple s.push_str instead
        } else {
            write!(s, "{rest}-{first}ay").unwrap();
        }
        s.push_str(" ");
    }
    s
}

use std::io;
pub fn company_department_registry_interface() {
    let mut department_registry: HashMap<String, Vec<String>> = HashMap::new();
    let mut response = String::new();
    loop {
        // dbg!(&department_registry);
        response.clear();
        let bytes_read = io::stdin()
            .read_line(&mut response)
            .expect("Failed to read line");

        if bytes_read == 0 {
            break;
        }
        let mut words = response.split_whitespace();
        let first_word = words.next().unwrap();
        match first_word.to_lowercase().as_str() {
            "add" => {
                let name = String::from(words.next().unwrap());
                let department = words.nth(1).unwrap();
                let names = department_registry
                    .entry(String::from(department))
                    .or_default();
                if !names.contains(&name) {
                    names.push(name);
                    names.sort();
                }
            }
            "list" => {
                if let Some(department) = words.next() {
                    if let Some(names) = department_registry.get(department) {
                        for name in names {
                            println!("{name}");
                        }
                    } else {
                        println!("No one found in department {department}")
                    }
                } else {
                    for (department, names) in department_registry.iter() {
                        println!("{department}");
                        for name in names {
                            println!("  {name}");
                        }
                    }
                }
            }

            _ => println!("Enter valid command:\nadd [name] to [department]\nlist [department]"),
        }
    }
}
