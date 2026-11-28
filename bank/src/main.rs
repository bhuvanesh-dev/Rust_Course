#[derive(Debug)]
struct Account {
    id: u32,
    name: String,
    balance: f64,
}

#[derive(Debug)]
struct Bank {
    accounts: Vec<Account>,
}

impl Bank {
    fn new() -> Self {
        Bank {
            accounts: Vec::new(),
        }
    }

    fn add_account(&mut self, account: Account) {
        self.accounts.push(account);
    }

    fn summary(&self) -> Vec<String> {
        self.accounts
            .iter()
            .map(|account| account.summary())
            .collect::<Vec<String>>()
    }

    fn total_balance(&self) -> f64 {
        self.accounts
            .iter()
            .map(|account| account.balance)
            .sum()
    }
}

impl Account {
    fn new(id: u32, name: String) -> Self {
        Account { id, name, balance: 0.0 }
    }

    fn deposit(&mut self, amount: f64) -> f64 {
        self.balance += amount as f64;
        self.balance
    }

    fn withdraw(&mut self, amount: f64) -> f64 {
        if self.balance >= amount {
            self.balance -= amount;
            self.balance
        } else {
            println!("Insufficient funds");
            self.balance
        }
    }

    fn summary(&self) -> String {
        format!("Account ID: {}, Name: {}, Balance: {}", self.id, self.name, self.balance)
    }
}

fn print_account(account: Account) {
    println!("{:?}", account);
}

fn main() {
    let mut bank = Bank::new();
    println!("{:?}", bank);
    let mut account = Account::new(1, String::from("me"));
    account.deposit(100.0);
    account.withdraw(50.0);
    println!("{}", account.summary());
    bank.add_account(account);
    println!("Total balance: {}", bank.total_balance());
    println!("Account summaries: {:?}", bank.summary());
    println!("{:?}", bank);
}
