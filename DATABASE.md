# Database

This document describes what each collumn in the db does.

## Accounts

- name TEXT NOT NULL UNIQE; is the name and is used to identify which transactions belong to which account. Thats also why its uniqe.
- description TEXT; is the description.
- type STRING NOT NULL; defines the type of the account. Bank, Cash, Investment, Loan, Lending
- starting_balance INTEGER NOT NULL; defines the starting balance.

## Transactions

- account TEXT NOT NULL; is the identifier that assings this transaction to an account.
- type TEXT NOT NULL; is the type of an transaction. It can be Expense, Income and Transfer.
- amount INTEGER NOT NULL; is the amount of the transaction and needs to be positive. The stored amount can be calculated be AMOUNT _ 10^2 for two decimal points and can be recovered with DB_AMOUNT _ 10^-2.
- datetime INTEGER NOT NULL; is the timestamp in unixtime format.
- payee TEXT; is the payee or payer of this transaction.
- category TEXT; is the category of this transaction.
- notes TEXT; are notes.
- reoccuring_transaction INTEGER; is set if this transaction came from a reoccuring transaction. Its the rowid of the reoccuring_transactions table.

## Reoccuring Transactions

- all collumns of transactions except reoccuring_transaction.
- reoccurance_intervall TEXT; is the intervall in which this transaction reoccures.
- last_execution INTEGER; is the last execution datetime in unixtime.
