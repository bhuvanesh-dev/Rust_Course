use super::media::Media;

// The Catalog struct holds a collection of Media items. It provides methods to add new media items and retrieve them by index.
pub struct Catalog {
    items: Vec<Media>,
}

// Implementing methods for the Catalog struct
// The new method initializes an empty catalog, the add method allows adding new media items to the catalog,
//  and the get_by_index method retrieves a media item by its index in the catalog.
impl Catalog {
    pub fn new() -> Self {
        Catalog { items: Vec::new() }
    }
    pub fn add(&mut self, item: Media) {
        self.items.push(item);
    }
    pub fn get_by_index(&self, index: usize) -> Option<&Media> {
        self.items.get(index)
    }
}
