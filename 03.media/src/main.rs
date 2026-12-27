// This code defines a simple media catalog system in Rust.
// It includes an enum `Media` that represents different types of media items,
// such as movies, books, audiobooks, podcasts, and a placeholder. Each variant of the enum can hold different data relevant to that media type.
#[derive(Debug)]
enum Media {
    Movie {
        title: String,
        director: String,
    },
    Book {
        title: String,
        author: String,
    },
    Audiobook {
        title: String,
    },
    Podcast(u32),
    Placeholder,
}

// Implementing methods for the Media enum
// This allows us to add functionality to the Media enum, such as generating descriptions for each media type.
// The description method returns a string that describes the media item based on its variant.
impl Media {
    fn description(&self) -> String {
        match self {
            Media::Movie { title, director } =>
                format!("Movie: {} directed by {}", title, director),
            Media::Book { title, author } => format!("Book: {} by {}", title, author),
            Media::Audiobook { title } => format!("Audiobook: {}", title),
            Media::Podcast(episode) => format!("Podcast episode number: {}", episode),
            Media::Placeholder => String::from("This is a placeholder media item."),
        }
    }
}

// The Catalog struct holds a collection of Media items. It provides methods to add new media items and retrieve them by index.
struct Catalog {
    items: Vec<Media>,
}

// Implementing methods for the Catalog struct
// The new method initializes an empty catalog, the add method allows adding new media items to the catalog,
//  and the getByIndex method retrieves a media item by its index in the catalog.
impl Catalog {
    fn new() -> Self {
        Catalog { items: Vec::new() }
    }
    fn add(&mut self, item: Media) {
        self.items.push(item);
    }
    fn getByIndex(&self, index: usize) -> Option<&Media> {
        self.items.get(index)
    }
}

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

    catalog.getByIndex(0).map(|item| println!("{}", item.description()));
}
