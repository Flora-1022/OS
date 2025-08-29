/*
 * 测试新的字符串函数
 * 这个文件用于验证新添加的字符串处理函数是否正常工作
 */

fn main() {
    println!("测试新的字符串函数...");
    
    // 测试字符串
    let text = ['H', 'e', 'l', 'l', 'o', ' ', 'W', 'o', 'r', 'l', 'd', '\0', 'x', 'x', 'x'];
    let number = ['1', '2', '3', '4', '5', '\0', 'x', 'x'];
    let mixed = ['H', 'e', 'l', 'l', 'o', '1', '2', '3', '\0', 'x', 'x'];
    let empty = ['\0', 'x', 'x'];
    let whitespace = [' ', '\t', ' ', '\0', 'x', 'x'];
    
    // 测试 safe_strlen
    println!("'Hello World' 长度: {}", safe_strlen(&text));
    println!("'12345' 长度: {}", safe_strlen(&number));
    println!("空字符串长度: {}", safe_strlen(&empty));
    
    // 测试字符串类型检查
    println!("'Hello World' 是字母: {}", is_alpha_str(&text));
    println!("'12345' 是数字: {}", is_numeric_str(&number));
    println!("'Hello123' 是字母数字混合: {}", is_alphanumeric_str(&mixed));
    println!("空字符串是空: {}", is_empty_str(&empty));
    println!("空白字符串是空白: {}", is_whitespace_str(&whitespace));
    
    // 测试原有的 strlen 函数
    println!("原有 strlen 结果: {}", strlen(&text));
    
    println!("所有测试完成！");
}

// 从 string.rs 导入的函数（这里只是声明，实际使用时需要正确导入）
fn safe_strlen(s: &[char]) -> usize {
    s.iter().take_while(|&&ch| ch != '\0').count()
}

fn is_alpha_str(s: &[char]) -> bool {
    s.iter().take_while(|&&ch| ch != '\0').all(|&ch| ch.is_alphabetic())
}

fn is_numeric_str(s: &[char]) -> bool {
    s.iter().take_while(|&&ch| ch != '\0').all(|&ch| ch.is_ascii_digit())
}

fn is_alphanumeric_str(s: &[char]) -> bool {
    s.iter().take_while(|&&ch| ch != '\0').all(|&ch| ch.is_alphanumeric())
}

fn is_empty_str(s: &[char]) -> bool {
    safe_strlen(s) == 0
}

fn is_whitespace_str(s: &[char]) -> bool {
    s.iter().take_while(|&&ch| ch != '\0').all(|&ch| ch.is_whitespace())
}

fn strlen(s: &[char]) -> usize {
    let mut len: usize = 0;
    while len < s.len() && s[len] != '\0' {
        len += 1;
    }
    len
}
