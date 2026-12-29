//! The core of WriteThen: the document model and the editing rules of WriteNow, without any user
//! interface. Each rule follows a behaviour observed in WriteNow and written down in `spec/`.

pub mod arrangement;
pub mod clock;
pub mod cluster;
pub mod code_page;
pub mod count;
pub mod definition;
pub mod document;
pub mod docx;
pub mod docx_read;
pub mod find;
pub mod foreign;
pub mod format;
mod formula;
pub mod graphic;
pub mod layout;
pub mod line_breaks;
pub mod mac_roman;
pub mod macwrite;
pub mod merge;
pub mod navigate;
pub mod numbers;
pub mod of_word;
pub mod paginate;
pub mod pict;
pub mod place;
pub mod preview;
pub mod print;
#[cfg(test)]
mod random;
pub mod region;
mod rooms;
pub mod rtf;
pub mod rtf_read;
pub mod ruler;
pub mod screen;
mod sections;
pub mod session;
pub mod spelling;
#[cfg(test)]
mod strange;
pub mod style;
pub mod table;
pub mod text_file;
mod unicode;
pub mod units;
pub mod view;
#[cfg(test)]
mod watch;
#[doc(hidden)]
pub mod whole;
pub mod wn;
pub mod wn2;
pub mod wn_write;
pub mod words;
