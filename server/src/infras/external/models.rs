#[derive(Default)]
pub enum TextDirections {
    RightToLeft,
    #[default]
    LeftToRight,
}

#[derive(Default)]
pub enum AvailableFormats {
    #[default]
    Json,
    Usfm,
    Epub,
    Pdf,
    Txt,
}

pub struct TranslationsMetadata {
    pub id: String,
    pub name: String, // english name
    pub website: String,
    pub license: String,
    pub license_url: String,
    pub language: String,
    pub text_direction: TextDirections,
    pub avaiable_formats: AvailableFormats,
    pub total_number_of_books: i32,
    pub total_number_of_chapters: i32,
    pub total_number_of_verses: i32,
    pub cover_image: String,
    pub author_name: String,
    pub description: String,
}

pub struct BooksMetadata {
    pub id: String,
    pub translation_id: String,
    pub cover_image: String,
    pub author_name: String,
    pub description: String,
    pub name: String,
    pub title: String,
    pub order: i32,
    pub number_of_chapters: i32,
    // get the first or last chapter api link
    // instead of the - "/api/BSB/GEN/1.json"
    // replace "BSB" with translation id
    // relpace "GEN" with book id
    // replace "1" with chapter number
    pub chapter_api_link: String,
    pub total_number_of_verses: i32,
}

#[derive(Default)]
pub enum ContentTypes {
    #[default]
    Verse,
    Heading,
    LineBreak,
}

#[derive(Default)]
pub enum ContentTextType {
    Content,
    #[default]
    Paragraph,
    Verse,
}

pub struct ChapterContents {
    pub translation_id: String,
    pub book_id: String,
    pub current_chapter_number: i32,
    pub content_type: ContentTypes,
    pub content_text_type: ContentTextType,
    pub content: Option<String>,
    pub paragraph: Option<String>,
    pub current_verse_number: i32,
}

#[allow(dead_code)]
pub struct TheBibleApi {
    pub translations: TranslationsMetadata,
    pub books: BooksMetadata,
    pub chapter_contents: ChapterContents,
}
