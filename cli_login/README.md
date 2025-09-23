# CLI Static Website with Login System

🌐 A simple command-line interface website built with Rust, featuring multiple authentication methods and an interactive user dashboard.

## Features

### 🔐 Authentication System
- **Manual Login**: Username and password authentication
- **Google OAuth**: Simulated Google OAuth authentication
- **GitHub OAuth**: Simulated GitHub OAuth authentication
- **Mock Database**: In-memory user storage with demo accounts

### 📊 User Dashboard
- User profile management
- Personal posts display
- Settings panel (coming soon)
- Secure logout functionality

### 🎨 Interactive CLI Interface
- Colorful terminal interface with emojis
- Menu-driven navigation
- Interactive prompts and selections
- Cross-platform compatibility

## Demo Accounts

For **Manual Login**, you can use these test accounts:
- **Username**: `admin` | **Password**: `password`
- **Username**: `john_doe` | **Password**: `john123`

## Installation

1. Make sure you have Rust installed on your system
2. Clone this repository
3. Navigate to the project directory
4. Run the following commands:

```bash
cargo build
cargo run
```

## Dependencies

- `colored` - Terminal color formatting
- `dialoguer` - Interactive CLI prompts
- `serde` & `serde_json` - Serialization/deserialization
- `uuid` - Unique identifier generation
- `rand` - Random data generation for OAuth simulation

## Project Structure

```
cli_login/
├── Cargo.toml          # Project dependencies and metadata
├── src/
│   └── main.rs         # Main application logic
└── target/             # Compiled artifacts (generated)
```

## Usage

1. **Run the application**:
   ```bash
   cargo run
   ```

2. **Navigate the main menu**:
   - 🔑 Login - Access authentication options
   - 📖 View Public Content - Browse public posts
   - ℹ️ About - Learn about the application
   - ❌ Exit - Close the application

3. **Choose your login method**:
   - 📝 **Manual Login**: Enter username and password
   - 🌐 **Google OAuth**: Simulated OAuth flow
   - 🐙 **GitHub OAuth**: Simulated OAuth flow

4. **After successful login**:
   - View your profile information
   - Browse your personal posts
   - Access settings (coming soon)
   - Logout securely

## Code Structure

### Core Components

- **`User`**: User data structure with authentication type tracking
- **`MockDatabase`**: In-memory database simulation
- **`CliWebsite`**: Main application logic and UI handling
- **`LoginType`**: Enum for different authentication methods

### Key Functions

- `manual_login()` - Handles username/password authentication
- `oauth_login()` - Simulates OAuth authentication flow
- `display_user_dashboard()` - User interface after login
- `display_main_menu()` - Main application navigation

## OAuth Simulation

The OAuth implementations are **mock/simulated** for demonstration purposes:

- **Google OAuth**: Simulates redirect and generates random Gmail addresses
- **GitHub OAuth**: Simulates redirect and generates random GitHub email addresses
- Both methods create temporary user sessions with unique UUIDs

## Technical Details

- **Language**: Rust (2024 Edition)
- **Architecture**: Single binary CLI application
- **Data Storage**: In-memory HashMap (no persistence)
- **Security**: Password input is hidden using `dialoguer::Password`
- **UI**: Terminal-based with colored output and interactive menus

## Future Enhancements

- [ ] Real OAuth integration with Google/GitHub APIs
- [ ] Persistent data storage (SQLite/JSON)
- [ ] User registration functionality
- [ ] Post creation and management
- [ ] Settings configuration
- [ ] Session management with expiration
- [ ] Password reset functionality

## License

This project is a demonstration/educational tool. Feel free to use and modify as needed.

## Contributing

This is a demo project, but suggestions and improvements are welcome!

---

Built with ❤️ using Rust 🦀