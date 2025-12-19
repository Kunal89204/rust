fn main() {
    let sentence = String::from("My name is kunal");
    let first_word = first_word(sentence);
    print!("First wors is: {}", first_word);
}

fn first_word(sentence: String) -> String {
    let mut ans = String::from("");
    for char in sentence.chars() {
        ans.push_str(char.to_string().as_str());
        if char == ' ' {
            break;
        }
    }
    return ans;
}
