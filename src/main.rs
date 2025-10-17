use reqwest;
use scraper::{Html, Selector};
use tokio;
use std::error::Error;
use std::fs::File;
use csv::Writer;


#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    println!("Fetching website...");

    // Step 1: Fetch the page
    let body = reqwest::get("https://youtube.com")
        .await?
        .text()
        .await?;

    println!("Page downloaded. Parsing links...\n");

    // Step 2: Parse HTML
    let document = Html::parse_document(&body);
    let selector = Selector::parse("a").unwrap();

    // Step 3: Create CSV file
    let file = File::create("links.csv")?;
    let mut wtr = Writer::from_writer(file);

    // Write header
    wtr.write_record(&["Text", "URL"])?;

    // Step 4: Extract and save links
    for element in document.select(&selector) {
        let link_text = element.text().collect::<Vec<_>>().join(" ").trim().to_string();
        if let Some(link) = element.value().attr("href") {
            println!("Found: {} -> {}", link_text, link);
            wtr.write_record(&[link_text, link.to_string()])?;
        }
    }

    // Step 5: Finalize and flush file
    wtr.flush()?;
    println!("\n✅ All links saved to 'links.csv'");

    Ok(())
}
