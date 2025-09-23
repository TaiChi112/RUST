# CLI Website Usage Examples

## Quick Start Examples

### 1. Manual Login Flow
```
🌐 Welcome to CLI Static Website
🔑 Login → 📝 Manual Login
Username: admin
Password: ******* (password)
✅ Login successful! Welcome, admin!
```

### 2. Google OAuth Flow
```
🌐 Welcome to CLI Static Website  
🔑 Login → 🌐 Google OAuth Login
🔄 Redirecting to OAuth provider...
🔐 Please authenticate in your browser...
✅ OAuth authentication successful!
📧 Authenticated as: user@gmail.com
```

### 3. GitHub OAuth Flow
```
🌐 Welcome to CLI Static Website
🔑 Login → 🐙 GitHub OAuth Login  
🔄 Redirecting to OAuth provider...
🔐 Please authenticate in your browser...
✅ OAuth authentication successful!
📧 Authenticated as: developer@github.com
```

## Dashboard Navigation Examples

### User Profile
```
📊 USER DASHBOARD
What would you like to do? → 📄 My Profile

👤 USER PROFILE
════════════════════════════════════════
🆔 User ID: 12345678-abcd-efgh-ijkl-mnopqrstuvwx
👤 Username: admin
📧 Email: admin@example.com
🔐 Login Method: Manual
════════════════════════════════════════
```

### My Posts
```
📊 USER DASHBOARD  
What would you like to do? → 📝 My Posts

📝 MY POSTS
════════════════════════════════════════

1. My First Post
   This is my first post on the platform!
   ──────────────────────────────────────────────────

2. Learning Rust
   Today I learned about ownership in Rust.
   ──────────────────────────────────────────────────

3. CLI Development
   Building CLI applications is really fun!
   ──────────────────────────────────────────────────
```

### Public Content (No Login Required)
```
🌐 Welcome to CLI Static Website
📖 View Public Content

📖 PUBLIC CONTENT
══════════════════════════════════════════════════

📄 Welcome to Our Platform
   This is a demo CLI website showcasing login functionality.
   ────────────────────────────────────────────────────────────

📄 Getting Started Guide
   Learn how to navigate through our command-line interface.
   ────────────────────────────────────────────────────────────
```

## Error Handling Examples

### Invalid Manual Login
```
📝 MANUAL LOGIN
Username: wronguser
Password: wrongpass
❌ Invalid credentials!
```

### Navigation Flow
```
Main Menu → Login → Manual Login → [Success] → Dashboard → Profile → Back → Logout → Main Menu → Exit
```

## Interactive Features

- **Arrow Keys**: Navigate through menu options
- **Enter**: Select menu items
- **Hidden Password Input**: Secure password entry
- **Colorful Interface**: Emoji and color-coded messages
- **Persistent Navigation**: Easy back-and-forth between sections

## Mock Data Examples

### Generated OAuth Users
- Google: user@gmail.com, demo@google.com, test@googlemail.com
- GitHub: developer@github.com, coder@users.noreply.github.com, opensource@github.io

### Demo Accounts
- admin / password
- john_doe / john123

This CLI website demonstrates modern terminal UI patterns with Rust! 🦀