trait Summary {
	fn summarize(&self) -> String;
}

struct Article {
	headline: String,
}
struct Tweet {
	text: String,
}

impl Summary for Article {
	fn summarize(&self) -> String {
		format!("Article: {}", self.headline)
	}
}
impl Summary for Tweet {
	fn summarize(&self) -> String {
		format!("Tweet: {}", self.text)
	}
}

pub fn traits() {
	let article = Article {
		headline: "rust 1.100.1".to_string(),
	};
	println!("{}", article.summarize());

	let tweet = Tweet {
		text: "Random".to_string(),
	};
	println!("{}", tweet.summarize());
}
