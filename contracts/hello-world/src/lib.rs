#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol, Vec};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Book(u32),       // Unique Book ID
    BookList,        // Vector of all book IDs
}

#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct Book {
    pub id: u32,
    pub title: Symbol,
    pub borrower: Option<Address>,
    pub is_available: bool,
}

#[contract]
pub struct LibraryContract;

#[contractimpl]
impl LibraryContract {
    /// Adds a new book to the library inventory
    pub fn add_book(env: Env, id: u32, title: Symbol) {
        // Ensure only authorized entity can add books (optional logic)
        let book = Book {
            id,
            title,
            borrower: None,
            is_available: true,
        };

        // Save the book
        env.storage().persistent().set(&DataKey::Book(id), &book);

        // Track ID in a list
        let mut list: Vec<u32> = env.storage().persistent().get(&DataKey::BookList).unwrap_or(Vec::new(&env));
        list.push_back(id);
        env.storage().persistent().set(&DataKey::BookList, &list);
    }

    /// Allows a user to borrow a book if it's available
    pub fn borrow_book(env: Env, borrower: Address, id: u32) {
        borrower.require_auth();

        let mut book: Book = env.storage().persistent().get(&DataKey::Book(id)).expect("Book not found");
        
        if !book.is_available {
            panic!("Book is already borrowed");
        }

        book.borrower = Some(borrower);
        book.is_available = false;

        env.storage().persistent().set(&DataKey::Book(id), &book);
    }

    /// Returns a book to the library
    pub fn return_book(env: Env, id: u32) {
        let mut book: Book = env.storage().persistent().get(&DataKey::Book(id)).expect("Book not found");
        
        let borrower = book.borrower.expect("Book was not borrowed");
        borrower.require_auth();

        book.borrower = None;
        book.is_available = true;

        env.storage().persistent().set(&DataKey::Book(id), &book);
    }

    /// Returns the details of a specific book
    pub fn get_book(env: Env, id: u32) -> Book {
        env.storage().persistent().get(&DataKey::Book(id)).expect("Book not found")
    }
}
