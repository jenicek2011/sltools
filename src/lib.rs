pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
use std::io::{self, Write};

pub fn input() -> String {
    let mut x = String::new();
    io::stdin().read_line(&mut x).unwrap();
    x.trim().to_string()
}

pub fn to_u32(x: String) -> u32 {
    x.parse().unwrap()
}

pub fn print(x: &str) {
    print!({}, x);
    io::stdout().flush().unwrap();
}
