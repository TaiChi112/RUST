use colored::*;
use dialoguer::{Input, Password, Select, theme::ColorfulTheme};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct User {
    id: String,
    username: String,
    email: String,
    login_type: LoginType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
enum LoginType {
    Manual,
    GoogleOAuth,
    GitHubOAuth,
}

#[derive(Debug, Clone)]
struct MockDatabase {
    users: HashMap<String, User>,
    sessions: HashMap<String, User>,
}

impl MockDatabase {
    fn new() -> Self {
        let mut db = MockDatabase {
            users: HashMap::new(),
            sessions: HashMap::new(),
        };
        
        // Mock users
        db.add_user("admin", "admin@example.com", "password", LoginType::Manual);
        db.add_user("john_doe", "john@gmail.com", "john123", LoginType::Manual);
        
        db
    }
    
    fn add_user(&mut self, username: &str, email: &str, _password: &str, login_type: LoginType) {
        let user = User {
            id: Uuid::new_v4().to_string(),
            username: username.to_string(),
            email: email.to_string(),
            login_type,
        };
        self.users.insert(username.to_string(), user);
    }
    
    fn authenticate(&self, username: &str, _password: &str) -> Option<User> {
        self.users.get(username).cloned()
    }
    
    fn oauth_login(&mut self, provider: &str, email: &str) -> User {
        let login_type = match provider {
            "google" => LoginType::GoogleOAuth,
            "github" => LoginType::GitHubOAuth,
            _ => LoginType::Manual,
        };
        
        let username = email.split('@').next().unwrap_or("user");
        let user = User {
            id: Uuid::new_v4().to_string(),
            username: username.to_string(),
            email: email.to_string(),
            login_type,
        };
        
        // Create session
        let session_id = Uuid::new_v4().to_string();
        self.sessions.insert(session_id, user.clone());
        
        user
    }
}

struct CliWebsite {
    database: MockDatabase,
    current_user: Option<User>,
}

impl CliWebsite {
    fn new() -> Self {
        CliWebsite {
            database: MockDatabase::new(),
            current_user: None,
        }
    }
    
    fn display_banner(&self) {
        println!("\n{}", "═".repeat(60).bright_cyan());
        println!("{}", "        🌐 WELCOME TO CLI STATIC WEBSITE 🌐".bright_yellow().bold());
        println!("{}", "═".repeat(60).bright_cyan());
        println!("{}", "   A simple command-line interface website experience".white());
        println!("{}", "═".repeat(60).bright_cyan());
    }
    
    fn display_home_page(&mut self) {
        self.display_banner();
        
        if let Some(user) = &self.current_user {
            println!("\n{} {}", "👋 Welcome back,".green(), user.username.bright_green().bold());
            println!("{} {}", "📧 Email:".white(), user.email.cyan());
            println!("{} {:?}", "🔐 Login Type:".white(), user.login_type);
            self.display_user_dashboard();
        } else {
            println!("\n{}", "🔒 You are not logged in".yellow());
            self.display_main_menu();
        }
    }
    
    fn display_main_menu(&mut self) {
        let options = vec![
            "🔑 Login",
            "📖 View Public Content",
            "ℹ️  About",
            "❌ Exit"
        ];
        
        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Please select an option")
            .default(0)
            .items(&options[..])
            .interact()
            .unwrap();
            
        match selection {
            0 => self.login_menu(),
            1 => self.view_public_content(),
            2 => self.show_about(),
            3 => self.exit(),
            _ => {}
        }
    }
    
    fn login_menu(&mut self) {
        println!("\n{}", "🔐 LOGIN OPTIONS".bright_blue().bold());
        println!("{}", "─".repeat(40).blue());
        
        let login_options = vec![
            "📝 Manual Login (Username/Password)",
            "🌐 Google OAuth Login",
            "🐙 GitHub OAuth Login",
            "⬅️  Back to Main Menu"
        ];
        
        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Choose your login method")
            .default(0)
            .items(&login_options[..])
            .interact()
            .unwrap();
            
        match selection {
            0 => self.manual_login(),
            1 => self.oauth_login("google"),
            2 => self.oauth_login("github"),
            3 => self.display_home_page(),
            _ => {}
        }
    }
    
    fn manual_login(&mut self) {
        println!("\n{}", "📝 MANUAL LOGIN".bright_green().bold());
        println!("{}", "─".repeat(30).green());
        
        println!("\n{}", "Demo accounts:".yellow());
        println!("  • {}: {}", "admin".cyan(), "password".dimmed());
        println!("  • {}: {}", "john_doe".cyan(), "john123".dimmed());
        
        let username: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("Username")
            .interact_text()
            .unwrap();
            
        let password = Password::with_theme(&ColorfulTheme::default())
            .with_prompt("Password")
            .interact()
            .unwrap();
            
        match self.database.authenticate(&username, &password) {
            Some(user) => {
                self.current_user = Some(user.clone());
                println!("\n{} Welcome, {}!", "✅ Login successful!".bright_green().bold(), user.username.bright_cyan());
                std::thread::sleep(std::time::Duration::from_secs(1));
                self.display_home_page();
            },
            None => {
                println!("\n{}", "❌ Invalid credentials!".bright_red().bold());
                std::thread::sleep(std::time::Duration::from_secs(1));
                self.login_menu();
            }
        }
    }
    
    fn oauth_login(&mut self, provider: &str) {
        let provider_icon = match provider {
            "google" => "🌐",
            "github" => "🐙",
            _ => "🔐"
        };
        
        println!("\n{} {} OAuth Login", provider_icon, provider.to_uppercase().bright_blue().bold());
        println!("{}", "─".repeat(30).blue());
        
        println!("{}", "🔄 Redirecting to OAuth provider...".yellow());
        std::thread::sleep(std::time::Duration::from_millis(500));
        
        println!("{}", "🔐 Please authenticate in your browser...".yellow());
        std::thread::sleep(std::time::Duration::from_millis(1000));
        
        // Mock OAuth flow
        let mock_emails = match provider {
            "google" => vec!["user@gmail.com", "demo@google.com", "test@googlemail.com"],
            "github" => vec!["developer@github.com", "coder@users.noreply.github.com", "opensource@github.io"],
            _ => vec!["user@example.com"]
        };
        
        let random_email = mock_emails[rand::random::<usize>() % mock_emails.len()];
        let user = self.database.oauth_login(provider, random_email);
        
        self.current_user = Some(user.clone());
        
        println!("\n{}", "✅ OAuth authentication successful!".bright_green().bold());
        println!("{} {}", "📧 Authenticated as:".white(), user.email.bright_cyan());
        
        std::thread::sleep(std::time::Duration::from_secs(1));
        self.display_home_page();
    }
    
    fn display_user_dashboard(&mut self) {
        println!("\n{}", "📊 USER DASHBOARD".bright_magenta().bold());
        println!("{}", "─".repeat(40).magenta());
        
        let dashboard_options = vec![
            "📄 My Profile",
            "📝 My Posts",
            "⚙️  Settings",
            "🔓 Logout",
            "⬅️  Back to Home"
        ];
        
        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("What would you like to do?")
            .default(0)
            .items(&dashboard_options[..])
            .interact()
            .unwrap();
            
        match selection {
            0 => self.show_profile(),
            1 => self.show_user_posts(),
            2 => self.show_settings(),
            3 => self.logout(),
            4 => self.display_home_page(),
            _ => {}
        }
    }
    
    fn show_profile(&mut self) {
        if let Some(user) = &self.current_user {
            println!("\n{}", "👤 USER PROFILE".bright_cyan().bold());
            println!("{}", "═".repeat(40).cyan());
            println!("🆔 User ID: {}", user.id.dimmed());
            println!("👤 Username: {}", user.username.bright_white().bold());
            println!("📧 Email: {}", user.email.cyan());
            println!("🔐 Login Method: {:?}", user.login_type);
            println!("{}", "═".repeat(40).cyan());
            
            println!("\n{}", "Press Enter to continue...".dimmed());
            std::io::stdin().read_line(&mut String::new()).unwrap();
            self.display_user_dashboard();
        }
    }
    
    fn show_user_posts(&mut self) {
        println!("\n{}", "📝 MY POSTS".bright_yellow().bold());
        println!("{}", "═".repeat(40).yellow());
        
        // Mock posts
        let posts = vec![
            ("My First Post", "This is my first post on the platform!"),
            ("Learning Rust", "Today I learned about ownership in Rust."),
            ("CLI Development", "Building CLI applications is really fun!"),
        ];
        
        for (i, (title, content)) in posts.iter().enumerate() {
            println!("\n{}. {}", (i + 1).to_string().bright_blue(), title.bright_white().bold());
            println!("   {}", content.white());
            println!("   {}", "─".repeat(50).dimmed());
        }
        
        println!("\n{}", "Press Enter to continue...".dimmed());
        std::io::stdin().read_line(&mut String::new()).unwrap();
        self.display_user_dashboard();
    }
    
    fn show_settings(&mut self) {
        println!("\n{}", "⚙️  SETTINGS".bright_magenta().bold());
        println!("{}", "═".repeat(30).magenta());
        println!("🔧 Change Password");
        println!("📧 Update Email");
        println!("🎨 Theme Settings");
        println!("🔔 Notifications");
        println!("{}", "═".repeat(30).magenta());
        
        println!("\n{}", "Settings functionality coming soon...".dimmed());
        println!("{}", "Press Enter to continue...".dimmed());
        std::io::stdin().read_line(&mut String::new()).unwrap();
        self.display_user_dashboard();
    }
    
    fn logout(&mut self) {
        if let Some(user) = &self.current_user {
            println!("\n{} {}", "👋 Goodbye,".yellow(), user.username.bright_yellow().bold());
        }
        self.current_user = None;
        println!("{}", "🔓 You have been logged out successfully.".green());
        std::thread::sleep(std::time::Duration::from_secs(1));
        self.display_home_page();
    }
    
    fn view_public_content(&mut self) {
        println!("\n{}", "📖 PUBLIC CONTENT".bright_green().bold());
        println!("{}", "═".repeat(50).green());
        
        let blogs = vec![
            ("Welcome to Our Platform", "This is a demo CLI website showcasing login functionality."),
            ("Getting Started Guide", "Learn how to navigate through our command-line interface."),
            ("OAuth Integration", "We support Google and GitHub OAuth for easy authentication."),
            ("Security Best Practices", "Your data security is our top priority."),
        ];
        
        for (title, content) in blogs {
            println!("\n📄 {}", title.bright_white().bold());
            println!("   {}", content.white());
            println!("   {}", "─".repeat(60).dimmed());
        }
        
        println!("\n{}", "Press Enter to continue...".dimmed());
        std::io::stdin().read_line(&mut String::new()).unwrap();
        self.display_home_page();
    }
    
    fn show_about(&mut self) {
        println!("\n{}", "ℹ️  ABOUT THIS WEBSITE".bright_cyan().bold());
        println!("{}", "═".repeat(50).cyan());
        println!("🌐 CLI Static Website Demo");
        println!("📅 Version: 1.0.0");
        println!("🛠️  Built with: Rust");
        println!("👨‍💻 Features:");
        println!("   • Manual Login System");
        println!("   • OAuth Integration (Google, GitHub)");
        println!("   • User Dashboard");
        println!("   • Mock Database");
        println!("   • Colorful CLI Interface");
        println!("{}", "═".repeat(50).cyan());
        
        println!("\n{}", "Press Enter to continue...".dimmed());
        std::io::stdin().read_line(&mut String::new()).unwrap();
        self.display_home_page();
    }
    
    fn exit(&self) {
        println!("\n{}", "👋 Thank you for visiting our CLI website!".bright_yellow().bold());
        println!("{}", "🌟 Have a great day!".bright_green());
        std::process::exit(0);
    }
    
    fn run(&mut self) {
        self.display_home_page();
    }
}

fn main() {
    let mut website = CliWebsite::new();
    website.run();
}
