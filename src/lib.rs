mod app;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum FinderError {
    #[error("Response is not a valid number")]
    InvalidNum,
    #[error("Response is not a valid menu option")]
    InvalidMenuOption,
    #[error("User has cancelled current operation")]
    Quit,
    #[error("Path does not exist")]
    NotFoundPath,
    #[error("Path is not a directory")]
    NonDirPath,
    #[error("Invalid search query received")]
    QueryError,
    #[error("System operation malfunctioned")]
    SystemError,
}

pub type FinderResult<T> = Result<T, FinderError>;

pub use app::{
    Choice, Config, DATE_FMT, DISPLAY_TOTAL, DirNode, DirNodeType, Entries, EntriesRef, MenuFlag,
    Nodes, NodesRef, ToTitlecase, config_routine, input_menu, input_num, input_str, input_true,
    print_bye, search_routine, view_sub_routine,
};
