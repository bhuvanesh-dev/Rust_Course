// The main.rs file serves as the entry point for the application.
// It imports the necessary modules and demonstrates how to use the Catalog and Media types defined in the content module.
mod content;

// The content module contains the definitions for the Media enum and the Catalog struct,
//  which are used to manage a collection of media items.
use content::{ catalog::Catalog, media::Media };

// The main function demonstrates how to use the Catalog and Media types.
// It creates a catalog, adds various media items to it, and retrieves and prints the description of the first item in the catalog.
fn main() {
    let mut catalog = Catalog::new();
    catalog.add(Media::Movie {
        title: String::from("Inception"),
        director: String::from("Christopher Nolan"),
    });
    catalog.add(Media::Book {
        title: String::from("1984"),
        author: String::from("George Orwell"),
    });
    catalog.add(Media::Audiobook {
        title: String::from("The Hobbit"),
    });
    catalog.add(Media::Podcast(42));
    catalog.add(Media::Placeholder);

    catalog.get_by_index(0).map(|item| println!("{}", item.description()));
}
