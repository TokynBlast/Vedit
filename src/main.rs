use pest::Parser;
use pest_derive::Parser;
use std::fs;

#[derive(Parser)]
#[grammar = "grammar.pest"]
struct VideoParser;

fn print_pair(pair: pest::iterators::Pair<Rule>, indent: usize) {
  let indent_str = "  ".repeat(indent);
  let rule_name = format!("{:?}", pair.as_rule());
  let text = pair.as_str();

  // Only show the text if it's short and leaf node
  if pair.into_inner().len() == 0 && text.len() < 50 {
    println!("{}{}: \"{}\"", indent_str, rule_name, text);
  } else {
    println!("{}{}", indent_str, rule_name);
  }

  // Recursively print children
  for inner_pair in pair.into_inner() {
    print_pair(inner_pair, indent + 1);
  }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let input = fs::read_to_string("test.ved")?;

  match VideoParser::parse(Rule::program, &input) {
    Ok(pairs) => {
      println!("✓ Parsed successfully!\n");
      for pair in pairs {
        print_pair(pair, 0);
      }
    },
    Err(e) => eprintln!("✗ Parse error: {}", e),
  }

  Ok(())
}
