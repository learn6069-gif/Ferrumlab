<div align="center">
  <img src="https://raw.githubusercontent.com/learn6069-gif/Ferrumlab/refs/heads/main/ferrumlab_logo_preview.png" alt="FerrumLab Logo" width="256" height="256">
  <h1>FerrumLab — Metallurgical & Materials Engineering Studio</h1>
  <p><strong>A native Rust desktop application (eframe/egui/egui_plot) featuring a ChatGPT-like AI Studio, interactive metallurgical diagrams, heat treatment tracking, alloy designer, and CBT-style exam preparation.</strong></p>
  
  [![Build Status](https://img.shields.io/badge/build-passing-brightgreen)](https://github.com)
  [![Rust](https://img.shields.io/badge/Rust-2021%20edition-orange)](https://rust-lang.org)
  [![egui](https://img.shields.io/badge/egui-0.31-blue)](https://github.com/emilk/egui)
  [![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)
</div>

---

## 🎯 Why FerrumLab?

**Metallurgy is hard.** Phase diagrams, TTT/CCT curves, heat treatment schedules, and mechanical property predictions require deep domain knowledge, precise calculations, and visual intuition. Existing tools are either:

- **Fragmented** — separate tools for phase diagrams, TTT curves, heat treatment tracking, quiz prep
- **Proprietary/Expensive** — Thermo-Calc, FactSage, JMatPro cost thousands per seat
- **Web-only** — require internet, no offline capability, data privacy concerns
- **Not AI-integrated** — can't ask "why does this CCT curve shift?" and get an expert explanation with live diagrams

**FerrumLab solves this** by combining:
- **All metallurgical tools in one native desktop app** (offline-first, no telemetry)
- **ChatGPT-like AI Studio** with streaming, stop/retry, rich markdown, and live `ferrum_diagram` rendering
- **7 AI providers** (OpenAI, Ollama, LM Studio, OpenRouter, Groq, DeepSeek, Custom) — cloud or fully local
- **Interactive diagrams** rendered via `egui_plot` from AI-generated `ferrum_diagram` JSON
- **CBT-style exam engine** with practice/timed/exam modes, diagram interpretation questions
- **Alloy designer** with AI property prediction (density, hardness, strength, corrosion, weldability)
- **100% native Rust** — fast, memory-safe, single binary (~9 MB), no Electron/bloat

---

## 🖼️ FerrumLab Logo

<div align="center">
  <img src="[https://raw.githubusercontent.com/learn6069-gif/Ferrumlab/refs/heads/main/ferrumlab_logo_preview.png](https://raw.githubusercontent.com/learn6069-gif/Ferrumlab/refs/heads/main/ferrumlab_logo_preview.png)" alt="FerrumLab Logo" width="256" height="256">
  <p><em>FerrumLab Logo — Iron (Fe) atom with crystal lattice</em></p>
</div>

---

## ✨ Core Features

### 🤖 AI Studio (ChatGPT-like Interface)
| Feature | Details |
|---------|---------|
| **Layout** | Left sidebar (sessions), center chat, right composer — ChatGPT-like |
| **Streaming** | Real-time SSE/NDJSON, **Stop** button mid-stream, **Retry** last prompt |
| **Markdown** | Headings, code blocks, bold/italic, lists, blockquotes, tables |
| **Diagrams** | AI outputs ```ferrum_diagram``` JSON → rendered live via `egui_plot` |
| **Stop/Retry** | Stop mid-stream, retry last question, Ctrl+Enter to send |
| **Sessions** | Persistent chat history, sidebar with titles, delete/rename |

### 🤖 7 AI Providers (Cloud + Local)
| Provider | Type | Default URL | Default Model |
|----------|------|-------------|---------------|
| OpenAI | Cloud | `https://api.openai.com/v1` | `gpt-4o-mini` |
| Ollama | Local | `http://localhost:11434/v1` | `llama3.1:8b` |
| LM Studio | Local | `http://localhost:1234/v1` | `local-model` |
| OpenRouter | Cloud | `https://openrouter.ai/api/v1` | `openai/gpt-4o-mini` |
| Groq | Cloud | `https://api.groq.com/openai/v1` | `llama-3.3-70b-versatile` |
| DeepSeek | Cloud | `https://api.deepseek.com/v1` | `deepseek-chat` |
| Custom OpenAI-Compatible | Any | `http://localhost:8000/v1` | `gpt-4o-mini` |

**Per-profile settings**: Base URL, API Key (show/hide), Model ID (fetch `/v1/models`), Temperature (0–1.5), Max Tokens (128–8192), Streaming toggle, System Prompt.

---

### 📐 Interactive Metallurgical Diagrams (10 Types)

| Diagram Type | X-Axis | Y-Axis | Use Case |
|--------------|--------|--------|----------|
| **TTT** | Time (log10 s) | Temp (°C) | Isothermal transformation, nose, bainite |
| **CCT** | Time (log10 s) | Temp (°C) | Continuous cooling, critical rates |
| **PhaseDiagram** | Composition (wt%) | Temp (°C) | Liquidus, solidus, solvus, invariant points |
| **Jominy** | Distance (mm) | HRC | Hardenability bands |
| **S-N Fatigue** | log10(N) | Stress (MPa) | Endurance limit, 10⁷ knee |
| **Creep** | Time (hr) | Strain (%) | 3 stages, Norton's law |
| **StressStrain** | Strain (%) | Stress (MPa) | Yield, UTS, necking |
| **AgeHardening** | log10(Time) | Hardness | GP zones, peak/overaging |
| **Diffusion** | Distance | Concentration | Fick's 2nd law profiles |
| **Tempering** | Temp (°C) | Hardness | 4 stages, embrittlement |

**AI generates** ```ferrum_diagram``` JSON → rendered live via `egui_plot` with zoom/pan/hover.

---

### 🧪 Alloy Designer & AI Property Prediction

**Input**: Element wt% (Fe, C, Cr, Ni, Mn, Mo, Si, Al, Cu, Ti, V, W, Co, N, B, Nb, Mg)
- Manual drag controls, total wt% validation, 5 presets (304SS, 4140, 6061Al, Ti-6Al-4V, H13)

**AI Prediction** (via dedicated system prompt):
- Primary phase & microstructure
- Crystal structure (BCC/FCC/HCP)
- Density (g/cm³, rule of mixtures)
- Melting range (°C, solidus/liquidus)
- Hardness (HV, HRC), Tensile/Yield (MPa), Elongation (%)
- Corrosion resistance, Weldability (CE IIW, preheat)
- Heat treatment recommendations, Applications, Risks
- **Confidence level** + **Export/Import JSON** + **Send to AI Chat**

---

### 📚 CBT-Style Exam Engine (Quiz/Exam/Prep)

| Mode | Time | Questions | Feedback |
|------|------|-----------|----------|
| **Practice** | Unlimited | 1 at a time | Immediate + explanation |
| **Timed Quiz** | 1 min/q | N questions | End review |
| **Full Exam** | 1.5 min/q | Mixed types | Full report |

**6 Question Types**: Multiple Choice, Numerical (±2%), True/False, Short Answer, Diagram Interpretation, Calculation (lever rule, Fick's, Hollomon-Jaffe)

**Diagram Interpretation**: AI provides `ferrum_diagram` spec → user analyzes → keyword rubric scoring

**Exam Report**: Score, time, weak topics, per-question review, pass/fail (70% threshold)

---

### 📚 Study Styles (5 Modes)
| Style | Focus |
|-------|-------|
| **Step-by-Step Tutor** | Numbered steps, define symbols, verify intuition |
| **Socratic Coach** | Ask guiding questions before giving answers |
| **Exam Prep Concise** | Equations, trick questions, key numbers |
| **Lab Engineer** | Furnace practice, quench severity, failure analysis |
| **Diagram-First** | Generate diagram first, then explain |

---

### ⚙️ Heat Treatment Tracker
- Multi-stage furnace schedules (austenitize, quench, temper, carburize, age)
- Live stage timer, HRC logger, distortion/oxidation risk flags
- Grossmann H-factor, quench severity, temper embrittlement warnings

---

### 🧮 Materials Calculators
- Lever Rule (mass fractions, tie-lines)
- Fick's 2nd Law carburizing/nitriding profiles
- Hall–Petch grain size strengthening
- Carbon Equivalent (IIW, Pcm)
- Hollomon-Jaffe tempering parameter
- Hollomon strain hardening
- Critical cooling rate (Jominy → ideal critical diameter)

---

### 🔬 Interactive Phase Diagrams (4 Systems)
| System | Features |
|-------|----------|
| **Fe–Fe₃C** | Eutectoid 0.76% C, A1/A3/Acm lines, proeutectoid α/Fe₃C |
| **Cu–Ni** | Isomorphous, liquidus/solidus, tie-lines, lever rule |
| **Al–Si** | Eutectic 12.6% Si, primary Al/Si, modification |
| **Pb–Sn** | Eutectic 61.9% Sn, solder alloys |

**Click anywhere** → Tie-line + Lever Rule solver → mass fractions + microconstituents

---

### 🔬 3D Crystal Lattice + 2D Microstructure Visualizer
- **3D**: Rotatable FCC/BCC/HCP/Diamond Cubic with octahedral/tetrahedral sites, slip planes
- **2D**: Live `egui::Painter` micrographs (pearlite lamellae, martensite needles, bainite, spheroidite)

---

### 🔌 MCP (Model Context Protocol) Integration
- **Stdio** (local subprocess) + **HTTP + Bearer** (remote) servers
- Paste `mcpServers` JSON (Claude Desktop/Cursor/OpenCode format)
- Auto-discover tools (`initialize` + `tools/list`)
- AI auto-invokes tools during chat with inline collapsible logs

---

### 🧠 Skills Installer & Registry
- Install from remote `SKILL.md` URLs, local `.md/.json`, auto-scan `./skills`, `~/.agents/skills`
- **Curated Metallurgy Registry**: Ashby Selection, CALPHAD, Fractography, Corrosion/Pourbaix, XRD/EBSD, ASTM Lab Reports
- Export to `SKILL.md` for sharing

---

## 🛠️ Building & Running (Windows MSVC)

```powershell
# Prerequisites: Visual Studio 2022 + Windows SDK + Rust (MSVC toolchain)
cmd /c '"C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" && cargo run --release --offline'
```

Or run the pre-built binary directly:
```powershell
.\target\release\ferrum_lab.exe
```

**State file**: `ferrum_lab_state.json` (auto-saved next to binary)

---

## 📁 Project Structure

```
repo/
├── main.rs                    # eframe entry, window config
├── app.rs                     # App state, tabs, persistence, main loop
├── models/
│   ├── ai.rs                  # AI models, profiles, prompts, CBT, token compression
│   ├── alloy_design.rs        # Alloy composition, AI prediction
│   ├── heat_treatment.rs      # Batch schedules, stages
│   ├── phase.rs               # Phase diagram systems
│   ├── ttt.rs                 # TTT/CCT/Jominy/S-N/Creep curves
│   ├── quiz.rs                # CBT exam types, sessions
│   ├── alloy_design.rs        # Alloy composition, prediction
│   ├── mcp.rs                 # MCP server/tool definitions
│   ├── phase.rs               # Phase diagram systems
│   ├── curves.rs              # TTT/CCT/Phase/Jominy/S-N curves
│   ├── calculators.rs         # Lever rule, Fick's, Hall-Petch, CE
│   ├── heat_treatment.rs      # Batch schedules
│   ├── skills.rs              # Skills registry, installation
│   └── mcp.rs                 # MCP server/tool configs
└── ui/
    ├── ai_view.rs             # Main ChatGPT-like chat view
    ├── alloy_design_view.rs   # Alloy designer + AI prediction
    ├── extensions_view.rs     # MCP/Skills management
    ├── heat_tracker_view.rs   # Heat treatment tracker
    ├── mechanics_view.rs      # Calculators + visualizers
    ├── phase_view.rs          # Phase diagrams
    ├── quiz_view.rs           # CBT exam interface
    ├── ttt_view.rs            # TTT/CCT/Jominy/S-N/Creep
    ├── visuals_view.rs        # 3D lattice + 2D micrographs
    ├── theme.rs               # Colors, frames, badges, components
    └── mod.rs
```

---

## 🔧 Configuration

### `ferrum_lab_state.json` (auto-saved)
```json
{
  "active_profile_idx": 0,
  "profiles": [...],
  "skills": [...],
  "custom_instructions": "",
  "sessions": [...],
  "active_session_idx": 0,
  "show_sessions_sidebar": true,
  "prompt_category": "DrawDiagrams",
  "attach_lab_context": true,
  "show_raw_diagram_json": false,
  "alloy_state": { ... }
}
```

### Provider Configuration (via ⚙ Settings)
| Field | Description |
|-------|-------------|
| Profile Name | Display name |
| Provider Preset | 7 options (OpenAI, Ollama, LM Studio, etc.) |
| Base URL | Auto-filled from preset, editable |
| API Key | Password field, show/hide, optional for local |
| Model ID | Text input + **Fetch /v1/models** button |
| Temperature | 0.0–1.5 slider |
| Max Tokens | 128–8192 drag |
| Streaming | Toggle |
| System Prompt | Custom per profile |

---

## 📦 Dependencies (Key)

| Crate | Purpose |
|-------|---------|
| `eframe` / `egui` | Immediate-mode GUI |
| `egui_plot` | Interactive plots (diagrams) |
| `ureq` | Blocking HTTP client (no async runtime) |
| `serde` / `serde_json` | Serialization |
| `chrono` | Date/time |
| `anyhow` | Error handling |

---

## 📜 License

MIT License — see [LICENSE](LICENSE.txt)

---

## 🤝 Contributing

1. Fork → feature branch → PR
2. Run `cargo fmt` and `cargo clippy`
3. Tests: `cargo test --offline`

---

## 🙏 Acknowledgments

- **egui/eframe** — Emil Ernerfeldt & contributors
- **egui_plot** — Interactive plotting
- **ureq** — Simple HTTP client
- **Metallurgy knowledge** — ASM Handbooks, Callister, Bhadeshia, Porter & Easterling

---

<div align="center">
  <img src="src/ferrumlab_logo_preview.png" alt="FerrumLab" width="128">
  <p><strong>FerrumLab</strong> — Where metallurgy meets AI</p>
  <p><em>Built with ❤️ in Rust</em></p>
</div>
