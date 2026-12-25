# Jarvis

<div align="center">

**A beautiful Linux system monitoring TUI for power users**

*Fast • Stylish • Extensible*

</div>

## Overview

Jarvis is a gorgeous terminal-based system monitoring and management tool for Linux that provides real-time system metrics, storage analysis, and an intelligent command discovery assistant. Built with Linux power users in mind, it delivers beautiful visualizations and runs smoothly even on resource-constrained systems.

### LocalMind JARVIS integration

This repository supplies the native Rust system dashboard. Conversational AI,
model selection, streaming, and agent workflows are owned by the LocalMind
backend so the dashboard and desktop application share one session and one
local-only Ollama gateway. With LocalMind installed, `jarvis` (without
arguments) opens the shared assistant; `jarvis assistant <request>` forwards a
request without shell evaluation. `jarvis monitor` continues to open the Rust
hardware dashboard. Set `LOCALMIND_JARVIS_BIN` if the `@jarvis` launcher is in a
non-standard location.

### Key Features

- **Real-time System Metrics**
  - CPU usage (global and per-core) with visual progress bars
  - Memory and swap monitoring with gauges
  - Disk usage across all mount points with tree visualization
  - Network I/O statistics with live rates
  - Temperature sensors (when available)

- **Storage Analyzer**
  - Parallel directory scanning using Rayon
  - Recursive size calculation
  - Identifies largest directories
  - Non-blocking background scans

- **Command Discovery Assistant**
  - Fuzzy search through Linux commands
  - Search by intent, not just command name
  - Category-based organization
  - Safety warnings for dangerous commands
  - Example usage for each command

- **Plugin Architecture**
  - Extensible plugin system
  - Easy integration of custom modules
  - Dynamic plugin loading

## Screenshots

### Metrics Dashboard
``` mathematica
┌────────────────────────────  Jarvis - System Monitor  ────────────────────────────┐
│ Storage │ Metrics │ Commands │ Settings                                           │
└───────────────────────────────────────────────────────────────────────────────────┘
┌─ CPU Cores ──────────────────────────┐┌─ Memory ──────────────────────────────────┐
│ CPU Cores - Overall Usage:  4.2%     ││  RAM Total:        15.3 GB                │
│ ══════════════════════════════════   ││  RAM Used:          7.36 GB               │
│  CPU 0   [===============     ] 3.2% ││  RAM Available:     7.89 GB               │
│  CPU 1   [=====           ]   1.2%   ││                                           │
│  CPU 2   [==========        ]  2.8%  ││  Memory: [=============      ]            │
│  CPU 3   [=              ]    0.5%   ││          48.3%                            │
│                                      ││  Swap:  358 MB / 4.00 GB                  │
└──────────────────────────────────────┘└───────────────────────────────────────────┘
┌─ Disks ──────────────────────────────┐┌─ Network ─────────────────────────────────┐
│ Disk Usage Summary                   ││ Network Status                            │
│                                      ││                                           │
│  * /         : [====           ] 23% ││  Received (Down):       10.9 GB           │
│    123 GB / 500 GB                   ││  Sent (Up):              615 MB           │
│                                      ││                                           │
│  * /home     : [========       ] 41% ││  RX Rate:  4.78 KB/s                      │
│    400 GB / 932 GB                   ││  TX Rate:  588 B/s                        │
│                                      ││                                           │
│  * /boot     : [         ]     9%    ││  Temperature: 61.8'C                      │
│    170 MB / 1.80 GB                  ││                                           │
└──────────────────────────────────────┘└───────────────────────────────────────────┘
│ CPU Usage: 23.4%                     ││ Total: 16.00 GB                           │
│                                      ││ Used:  8.24 GB                            │
│ Core  0: ████░░░░░░                  ││ Free:  7.76 GB                            │
│ Core  1: ██████░░░░                  ││                                           │
│ Core  2: ███░░░░░░░                  ││ ███████████████░░░░░░                     │
│ Core  3: █████░░░░░                  ││ 51.5%                                     │
│                                      ││                                           │
│                                      ││ Swap: 512.00 MB / 2.00 GB                 │
└──────────────────────────────────────┘└───────────────────────────────────────────┘
```

### Storage Analysis
``` mathematica
┌─ Directory Sizes (Largest First) ─────────────────────────────┐
│ Path                              │ Size      │ Files         │
├───────────────────────────────────┼───────────┼───────────────┤
│ /home/user/.cache                 │ 4.23 GB   │ 18,432        │
│ /var/log                          │ 2.15 GB   │ 3,421         │
│ /var/lib/docker                   │ 15.87 GB  │ 52,103        │
└───────────────────────────────────────────────────────────────┘
```

### Command Assistant
```mathematica
┌─ Search ──────────────────────────────────────────────────────┐
│ Search: disk usage█                                           │
└───────────────────────────────────────────────────────────────┘
┌─ Commands ────────────────────────────────────────────────────┐
│ df -h - Display disk space usage in human-readable format     │
│   Example: df -h                                              │
│                                                               │
│ du -sh * - Show disk usage of directories in current path     │
│   Example: du -sh /var/log/*                                  │
│                                                               │
│ ncdu - Interactive disk usage analyzer                        │
│   Example: ncdu /var                                          │
└───────────────────────────────────────────────────────────────┘
```

## Installation

### Prerequisites

- Linux operating system
- Rust toolchain (stable) - [Install Rust](https://rustup.rs/)

### Build from Source

```bash
# Clone the repository
git clone https://github.com/ravindran-dev/Jarvis.git
cd Jarvis

# Build in release mode
cargo build --release

# Launch the dashboard
./target/release/jarvis monitor

# Or run the client directly during development
cargo run -- monitor

# Optional: Install to system
cargo install --path jarvis
```

For a Zsh shortcut that works from any directory, add this to `~/.zshrc`
(replace the path with your checkout location):

```zsh
alias jarvis='bash /home/ravi/Jarvis/launch.sh'
```

Open a new terminal after updating the alias. `jarvis` opens the dashboard;
`jarvis commands` lists commands. The workspace defaults to the client, so
`cargo run` does not confuse it with `jarvis-daemon`. To build both binaries
for system installation, use `cargo build --workspace --release`.

The shortcut runs the compiled client directly. After editing Rust sources,
run `jarvis --rebuild` to rebuild and launch, or `jarvis --rebuild commands`
to rebuild and list commands. Build warnings are saved in
`target/jarvis-build.log`; build failures are printed and stop the launch.

### Dependencies

SysTide automatically handles all Rust dependencies through Cargo:

- `ratatui` - Terminal UI framework
- `crossterm` - Cross-platform terminal manipulation
- `sysinfo` - System information gathering
- `procfs` - Linux /proc filesystem parsing
- `walkdir` - Recursive directory traversal
- `rayon` - Data parallelism
- `fuzzy-matcher` - Fuzzy string matching
- `serde` & `serde_json` - Serialization

## Usage

### Running SysTide

```bash
# Start the application
Jarvis

# With verbose logging
RUST_LOG=debug Jarvis
```

### Keyboard Navigation

#### Global Keys
- `Tab` / `Shift+Tab` - Switch between screens
- `←` `→` / `h` `l` - Navigate left/right
- `q` / `Ctrl+C` - Quit application

#### Screen-Specific Keys

**Storage Screen**
- `↑` `↓` / `j` `k` - Navigate list
- `r` - Rescan directories
- `Enter` - View directory details (future)

**Metrics Screen**
- `r` - Force refresh metrics

**Commands Screen**
- `↑` `↓` / `j` `k` - Navigate command list
- `/` - Enter search mode
- `Enter` - Execute selected command (with confirmation)
- `Esc` - Exit search mode

**Settings Screen**
- View and modify configuration (future)

## Configuration

### Custom Command Database

SysTide looks for a custom command database at:
```
~/.config/Jarvis/commands.json
```

Create this file to add your own commands:

```json
[
  {
    "command": "your-command",
    "description": "What this command does",
    "example": "your-command --flag",
    "category": "Custom",
    "dangerous": false,
    "tags": ["custom", "example"]
  }
]
```

### Log Configuration

Set log level via environment variable:
```bash
export RUST_LOG=info    # info, debug, warn, error
```

## Architecture

### Project Structure

``` mathemtica
Jarvis/
├── src/
│   ├── main.rs              # Application entry point
│   ├── app.rs               # Core application state & event loop
│   ├── ui/
│   │   ├── layout.rs        # Screen layouts and routing
│   │   └── widgets.rs       # Reusable UI components
│   ├── system/
│   │   ├── metrics.rs       # System metrics collection
│   │   └── storage.rs       # Storage analysis engine
│   ├── commands/
│   │   └── index.rs         # Command database & search
│   ├── plugins/
│   │   └── mod.rs           # Plugin system interface
│   └── utils/
│       └── format.rs        # Formatting utilities
├── Cargo.toml               # Project manifest
├── commands.json            # Default command database
└── README.md
```

### Module Responsibilities

#### `main.rs`
- Terminal initialization and cleanup
- Error handling and logging setup
- Application bootstrap

#### `app.rs`
- Central application state management
- Event loop coordination
- Keyboard input handling
- Screen navigation

#### `ui/layout.rs`
- Screen layout definitions
- Widget composition
- Responsive design

#### `ui/widgets.rs`
- Custom widget implementations
- Data visualization components
- Progress bars and indicators

#### `system/metrics.rs`
- CPU, memory, disk, network monitoring
- Temperature sensor reading
- Data collection via `sysinfo` and `procfs`

#### `system/storage.rs`
- Parallel directory scanning with Rayon
- Recursive size calculation
- Background thread management
- Non-blocking updates

#### `commands/index.rs`
- Command database management
- Fuzzy search implementation
- JSON serialization/deserialization
- Safety checks for dangerous commands

#### `plugins/mod.rs`
- Plugin trait definition
- Plugin registration and lifecycle
- Dynamic plugin loading (future)

## Performance

Jarvis is designed for efficiency:

- **Parallel Processing**: Directory scanning uses Rayon for multi-core utilization
- **Non-blocking I/O**: Storage scans run in background threads
- **Efficient Rendering**: Only redraws on state changes or intervals
- **Minimal Allocations**: Reuses buffers where possible
- **Low Memory**: Typically uses < 10MB RAM

### Benchmarks

On a typical system:
- Startup time: < 100ms
- UI refresh rate: 60 FPS
- Storage scan: ~1GB/s (depends on I/O)
- CPU usage (idle): < 1%

## Development

### Building for Development

```bash
# Build with debug symbols
cargo build

# Run with hot reloading (requires cargo-watch)
cargo install cargo-watch
cargo watch -x run

# Run tests
cargo test

# Check code without building
cargo check

# Format code
cargo fmt

# Lint with Clippy
cargo clippy
```

### Creating a Plugin

Implement the `Plugin` trait:

```rust
use Jarvis::plugins::Plugin;

pub struct MyPlugin {
    name: String,
    data: String,
}

impl Plugin for MyPlugin {
    fn name(&self) -> &str {
        &self.name
    }

    fn update(&mut self) {
        // Update plugin state
        self.data = "Updated data".to_string();
    }

    fn render(&self) -> String {
        // Return display string
        format!("My Plugin: {}", self.data)
    }
}
```

Register in `app.rs`:
```rust
let plugin = Box::new(MyPlugin::new());
app.plugins.register(plugin);
```


## Contributing

Contributions are welcome! Please follow these guidelines:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Write tests for new functionality
4. Ensure all tests pass (`cargo test`)
5. Format code (`cargo fmt`)
6. Run Clippy (`cargo clippy`)
7. Commit changes (`git commit -m 'Add amazing feature'`)
8. Push to branch (`git push origin feature/amazing-feature`)
9. Open a Pull Request

## Troubleshooting

### Temperature sensors not showing

Some systems require additional kernel modules:
```bash
sudo modprobe coretemp  # Intel
sudo modprobe k10temp   # AMD
```

### Permission denied for certain operations

Some metrics require elevated privileges:
```bash
sudo Jarvis
```

### Storage scan too slow

Adjust scan paths in `src/system/storage.rs` to exclude large directories:
```rust
let scan_paths = vec![
    home_dir.clone(),
    // Comment out large paths
    // PathBuf::from("/var/lib/docker"),
];
```

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

<!-- about-the-author:start -->

<br />

<div align="center">

<img src="https://capsule-render.vercel.app/api?type=waving&color=gradient&customColorList=6,11,20&height=120&section=header&text=About%20the%20Author&fontSize=30&fontColor=ffffff&fontAlignY=65&animation=fadeIn" width="100%" alt="About the Author" />

<a href="https://github.com/ravindran-dev">
  <img src="https://avatars.githubusercontent.com/ravindran-dev?size=220" width="110" alt="Ravindran S" />
</a>

<h3>Ravindran S</h3>

<a href="https://github.com/ravindran-dev">
  <img src="https://readme-typing-svg.demolab.com?font=Fira+Code&weight=500&size=16&duration=2800&pause=900&color=7F3FF2&center=true&vCenter=true&width=520&height=32&lines=AI+%26+ML+Engineer;Linux+%26+Systems+Builder;Full-Stack+Developer;Edge+AI+%C2%B7+Wayland+%C2%B7+Rust" alt="AI & ML Engineer · Linux & Systems Builder · Full-Stack Developer" />
</a>

<p>
  <img src="https://img.shields.io/badge/B.E.%20CSE%20(AI%20%26%20ML)-Chennai%20Institute%20of%20Technology-7F3FF2?style=flat-square" alt="B.E. CSE (AI & ML), Chennai Institute of Technology" />
  <img src="https://img.shields.io/badge/Based%20in-Chennai%2C%20India-1f2937?style=flat-square" alt="Chennai, India" />
</p>

<sub>I build keyboard-first Linux desktops, small and fast edge-AI models, and full-stack products that run where people need them.</sub>

<br /><br />

<table>
  <tr>
    <td align="center" width="25%"><img src="https://raw.githubusercontent.com/Tarikul-Islam-Anik/Animated-Fluent-Emojis/master/Emojis/Animals/Penguin.png" width="36" alt="" /><br /><b>Linux &amp; Systems</b><br /><sub>Wayland desktops, Arch tooling, kernel-level security</sub></td>
    <td align="center" width="25%"><img src="https://raw.githubusercontent.com/Tarikul-Islam-Anik/Animated-Fluent-Emojis/master/Emojis/Hand%20gestures/Brain.png" width="36" alt="" /><br /><b>Edge AI &amp; ML</b><br /><sub>Sub-1 GFLOP vision models, local LLM agents</sub></td>
    <td align="center" width="25%"><img src="https://raw.githubusercontent.com/Tarikul-Islam-Anik/Animated-Fluent-Emojis/master/Emojis/Objects/Laptop.png" width="36" alt="" /><br /><b>Full-Stack</b><br /><sub>FastAPI, TypeScript and Next.js, native Kotlin</sub></td>
    <td align="center" width="25%"><img src="https://raw.githubusercontent.com/Tarikul-Islam-Anik/Animated-Fluent-Emojis/master/Emojis/Objects/Keyboard.png" width="36" alt="" /><br /><b>R NVIM</b><br /><sub>A fast, keyboard-first Neovim setup</sub></td>
  </tr>
</table>

<br />

<img src="https://skillicons.dev/icons?i=py,cpp,rust,go,ts,react,fastapi,pytorch,linux,arch,docker,aws&theme=dark" alt="Python, C++, Rust, Go, TypeScript, React, FastAPI, PyTorch, Linux, Arch, Docker, AWS" />

<br /><br />

<a href="https://ravindran-dev.github.io"><img src="https://img.shields.io/badge/Portfolio-ravindran--dev.github.io-7F3FF2?style=for-the-badge&logo=googlechrome&logoColor=white" alt="Portfolio" /></a>
<a href="https://github.com/ravindran-dev"><img src="https://img.shields.io/badge/GitHub-ravindran--dev-181717?style=for-the-badge&logo=github&logoColor=white" alt="GitHub" /></a>
<a href="https://www.linkedin.com/in/ravindran-s-982702327"><img src="https://img.shields.io/badge/LinkedIn-Ravindran%20S-0A66C2?style=for-the-badge&logo=linkedin&logoColor=white" alt="LinkedIn" /></a>
<br />
<a href="https://leetcode.com/u/ravindrans_dev/"><img src="https://img.shields.io/badge/LeetCode-ravindrans__dev-FFA116?style=for-the-badge&logo=leetcode&logoColor=111111" alt="LeetCode" /></a>
<a href="https://stackoverflow.com/users/32134462/ravindran-s"><img src="https://img.shields.io/badge/Stack%20Overflow-Ravindran%20S-F58025?style=for-the-badge&logo=stackoverflow&logoColor=white" alt="Stack Overflow" /></a>
<a href="mailto:ravindrans.dev@gmail.com"><img src="https://img.shields.io/badge/Email-ravindrans.dev%40gmail.com-EA4335?style=for-the-badge&logo=gmail&logoColor=white" alt="Email" /></a>

<br /><br />

<a href="https://github.com/ravindran-dev"><img src="https://img.shields.io/github/followers/ravindran-dev?label=Follow%20%40ravindran-dev&style=social" alt="Follow @ravindran-dev" /></a>

<sub>If this project helped you, a star on the repo means a lot.</sub>

<img src="https://capsule-render.vercel.app/api?type=waving&color=gradient&customColorList=6,11,20&height=90&section=footer" width="100%" alt="" />

</div>

<!-- about-the-author:end -->
