// This code defines a simple media catalog system in Rust.
// It includes an enum `Media` that represents different types of media items,
// such as movies, books, audiobooks, podcasts, and a placeholder. Each variant of the enum can hold different data relevant to that media type.
#[derive(Debug)]
pub enum Media {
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
    pub fn description(&self) -> String {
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
