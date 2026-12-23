use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Book {
    pub id: String,
    pub title: String,
    pub authors: Vec<String>,
    pub language: Option<String>,
    pub path: PathBuf,
    pub cover_path: Option<PathBuf>,
    pub last_read: Option<i64>,
    pub progress: f32,
}

impl Book {
    pub async fn from_path(path: PathBuf) -> crate::error::Result<Self> {
        let file_name = path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Unknown")
            .to_string();
        
        Ok(Book {
            id: uuid::Uuid::new_v4().to_string(),
            title: file_name,
            authors: vec![],
            language: None,
            path,
            cover_path: None,
            last_read: None,
            progress: 0.0,
        })
    }
}

pub struct Library {
    books: Vec<Book>,
    db_path: PathBuf,
}

impl Library {
    pub fn empty() -> Self {
        Self { books: Vec::new(), db_path: PathBuf::new() }
    }

    pub async fn new(config_dir: PathBuf) -> crate::error::Result<Self> {
        let db_path = config_dir.join("library.json");
        let books = if db_path.exists() {
            let content = async_fs::read_to_string(&db_path).await?;
            serde_json::from_str(&content).unwrap_or_default()
        } else { Vec::new() };
        Ok(Self { books, db_path })
    }

    pub async fn add(&mut self, book: Book) -> crate::error::Result<()> {
        self.books.push(book);
        self.save().await
    }

    pub async fn save(&self) -> crate::error::Result<()> {
        let content = serde_json::to_string_pretty(&self.books)?;
        async_fs::write(&self.db_path, content).await?;
        Ok(())
    }

    pub fn all(&self) -> &[Book] { &self.books }
}
