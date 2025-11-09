# Home Accounting

This app tracks your expenses and income.
Its simple and easy to use, but also makes it easy to know where your money went and where it came from.


## Client

The HomeAccounting Client is a library on which a UI can be build on top on.
It has a simple interface to use and is capable to sync the local transactions to the HomeAccounting Server.

A transaction consists of:
- Account
- Amount (with the respective sign for expenses and income)
- Date / Time
- Payee / Payer
- Category
- Notes

A account consists of:
- Name
- Description
- Type
- Starting Balance

A account can have these types:
- Assets
  - Bank
  - Cash
  - Investment
- Liabilities
  - Loan
- Other
  - Lending

Transactions are assigned to a Account.

There are also reoccuring transactions per account.

A reoccuring transaction holds all fields of a transaction and:
- Reoccurance Intervall
  - Daily
  - Weekly
  - Work Weekly
  - Monthly
  - Annually
  - Custom


## Server

The server is planned for the future.
