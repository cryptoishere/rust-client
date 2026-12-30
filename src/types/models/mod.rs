use crate::api::models::transaction::{TransferTransaction, TransferTransactionV3, Transaction};

pub type TransactionU64 = Transaction<u64, u64>;

pub type TransferTransactionU64 = TransferTransaction<u64, u64>;

pub type TransferTransactionV3U64 = TransferTransactionV3<u64, u64>;
