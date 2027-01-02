<!-- This README is a modified derivative of the VectorCraft project documentation. -->

<h1 align="center">
  <img src="assets/app-icon/figureide-app-icon.png" width="58" alt=""><br>
  FigureIDE
</h1>

<p align="center">
  <strong>Build editable scientific figures from R plots.</strong><br>
  Arrange panels, match axes and refresh your results without rebuilding the layout.
</p>

<p align="center">
  <a href="https://newkor3185-blip.github.io/FigureIDE-homepage/">Website</a> &nbsp; · &nbsp;
  <a href="#downloads"><strong>Download v0.3.3</strong></a> &nbsp; · &nbsp;
  <a href="#try-the-demo">Try the demo</a> &nbsp; · &nbsp;
  <a href="#install">Install</a> &nbsp; · &nbsp;
  <a href="#build-from-source">Build</a> &nbsp; · &nbsp;
  <a href="https://github.com/newkor3185-blip/FigureIDE/issues">Issues</a>
</p>

[![FigureIDE demo showing four ggplots added to an artboard, aligned in a grid and refreshed after an R edit](docs/images/figureide/four-plots.gif)](https://newkor3185-blip.github.io/FigureIDE-homepage/#workflow)

<p align="center">
  <a href="https://newkor3185-blip.github.io/FigureIDE-homepage/#workflow"><strong>Watch the full demo</strong></a> &nbsp; 33 s &nbsp; / &nbsp;
  <a href="docs/images/figureide/four-plots.mp4?raw=1">Download MP4</a> &nbsp; / &nbsp;
  <a href="examples/pulse/Pulse.R">Get Pulse.R</a> &nbsp; / &nbsp;
  <a href="https://youtu.be/ay1fmnCTgsg">YouTube walkthrough</a>
</p>

## Downloads

Choose your platform. FigureIDE runs as a desktop app. You can edit vector artwork, open saved figures and export SVG or PDF without installing R.

| Platform | Download | Getting started |
| --- | --- | --- |
| Windows x64 | [Portable ZIP](https://github.com/newkor3185-blip/FigureIDE/releases/download/figureide-v0.3.3/FigureIDE-v0.3.3-Windows-x64.zip) | Extract and run `FigureIDE.exe` |
| macOS · Apple Silicon | [App ZIP](https://github.com/newkor3185-blip/FigureIDE/releases/download/figureide-v0.3.3/FigureIDE-v0.3.3-macOS-AppleSilicon.zip) | Move to Applications · not notarized |
| macOS · Intel | [App ZIP](https://github.com/newkor3185-blip/FigureIDE/releases/download/figureide-v0.3.3/FigureIDE-v0.3.3-macOS-Intel.zip) | Move to Applications · not notarized |
| Linux x86_64 | [Portable tar.gz](https://github.com/newkor3185-blip/FigureIDE/releases/download/figureide-v0.3.3/FigureIDE-v0.3.3-Linux-x86_64.tar.gz) | Extract and run `./FigureIDE` · experimental |

[All releases](https://github.com/newkor3185-blip/FigureIDE/releases) · [What's new in v0.3.3](https://github.com/newkor3185-blip/FigureIDE/releases/tag/figureide-v0.3.3) · [Verify v0.3.3 checksums](https://github.com/newkor3185-blip/FigureIDE/releases/download/figureide-v0.3.3/SHA256SUMS)

> **Updating from Windows v0.3.0 or earlier?** Save your work and R objects, close FigureIDE and extract the new ZIP into a fresh writable folder. Older updaters may reject valid ZIP paths. Check your projects in the new version before removing the old folder.

## Try the demo

[Pulse.R](examples/pulse/Pulse.R) generates two synthetic signals and four named ggplots. The blue series is the control and the coral series is the pulse. No data download is required.

1. **Run the script.** [Set up R](#set-up-r), create a landscape artboard (166 × 132 mm in the demo), open `Pulse.R` and click **Source all**.
2. **Place the plots.** In **Graph → Plots**, enable **Keep list open** and click **Add to Artboard** for each plot, A through D.
3. **Align the figure.** Choose **Panels → Arrange → 2 columns**. Open **Style all** to match fonts, panel letters and axis offsets across the artboard.
4. **Change the result.** In the expression for `pulse$peak`, replace `minute - 12` with `minute - 18`. Run **Source all** again. The signal peak shifts six minutes to the right while the panels stay in place.

<details>
<summary><strong>Explore the workspace</strong> · Source, Environment, canvas and Graph</summary>

![FigureIDE workspace with Pulse.R, the four-panel figure and connected R objects](docs/images/figureide/pulse-workspace.png)

- **Source and Console** share a persistent R session. Use `Ctrl+Enter` to run an expression or selection. Choose **Folder → Use script folder** for scripts that read relative paths.
- **Environment** shows objects and opens data tables. **Plots** keeps previews available for closer inspection.
- **Graph → Edit plot** controls individual panels. Use the canvas tools to add text, shapes and other vector annotations.

</details>

## Install

Verify your archive against [SHA256SUMS](https://github.com/newkor3185-blip/FigureIDE/releases/download/figureide-v0.3.3/SHA256SUMS) before extracting it. R and R packages are installed separately.

<details>
<summary><strong>Windows</strong> · Portable installation</summary>

Extract the ZIP to a writable local folder and start `FigureIDE.exe`. Keep the executable and its accompanying files together. Install [R for Windows](https://cran.r-project.org/bin/windows/base/) for linked plots. If FigureIDE cannot find R, add the R `bin` directory to `PATH` and restart FigureIDE.

</details>

<details>
<summary><strong>macOS</strong> · Apple Silicon and Intel</summary>

Extract the ZIP for your processor and move `FigureIDE.app` to Applications. The bundles are ad-hoc signed and lack Apple notarization. Gatekeeper may block them. Review [Apple's guidance](https://support.apple.com/en-us/102445) and use only builds you trust.

Install [R for macOS](https://cran.r-project.org/bin/macosx/) or run `brew install r`. FigureIDE checks `PATH`, `R_HOME` and common CRAN framework and Homebrew locations. See the [macOS validation notes](docs/figureide-macos.md) for automated coverage and outstanding manual checks on physical Macs.

</details>

<details>
<summary><strong>Linux</strong> · Experimental x86_64 support</summary>

Extract the tarball and run `./FigureIDE` from a graphical desktop. Testing covered Ubuntu 26.04 LTS with XFCE over XRDP using Mesa software rendering. Wayland and GPU acceleration still need validation. See [Linux validation and limitations](docs/figureide-linux.md).

The Linux desktop needs X11 or Wayland runtime libraries, Vulkan or OpenGL/Mesa, fontconfig, and
FreeType. Debian/Ubuntu X11 runtime packages include `libx11-6`, `libxcb1`, `libxcb-xkb1`,
`libxkbcommon0`, `libxkbcommon-x11-0`, `libxcursor1`, `libxrandr2`, and `libxi6`; Vulkan software
rendering is available with `mesa-vulkan-drivers`. Desktop file picking uses an XDG Desktop Portal
provider when available and may fall back to `zenity`.

</details>

### Set up R

Install [R](https://cran.r-project.org/) and check that `Rscript --version` works in a terminal. Run this once in R for the demo and linked ggplot editing.

```r
install.packages(c("ggplot2", "svglite", "systemfonts"),
                 repos = "https://cloud.r-project.org")
```

Restart FigureIDE after installing R. The desktop app can check for updates in the background and asks before installing. Supported Windows and Linux portable installations can update in place. On macOS, install the verified download manually. See [update channels and settings](docs/updates.md).

## Projects and examples

A `.fide` file stores an editable figure. Save a project to keep scripts, figures and assets together. Opening a project leaves R code and saved variables inactive. For a trusted project, use **Graph → Panels → Restore R workspace** to load its saved objects, then **Update All** to refresh the artwork.

<details>
<summary><strong>Project folder structure</strong></summary>

```text
MyAnalysis/
├── project.json
├── scripts/
│   └── analysis.R
├── figures/
│   └── Figure_01.fide
├── workspace/
│   └── workspace.RData   # only when requested
└── assets/
```

</details>

<details>
<summary><strong>Public RNA-seq example</strong> · Bioconductor airway</summary>

The [airway example](examples/airway/) includes an R analysis script, a PCA plot, an MA plot, a volcano plot and other results from the public Bioconductor dataset. It requires additional CRAN and Bioconductor packages. Review the script and any serialized `.RData` file before loading or redistributing them.

The script writes to `airway_analysis_results/` relative to the R working directory. Adjust `OUTPUT_DIR` to change the destination.

</details>

## Build from source

Install Rust and Git. Linux users should install the native dependencies listed below first.

```sh
git clone https://github.com/newkor3185-blip/FigureIDE.git
cd FigureIDE
cargo build --locked --release -p vectorcraft
```

On Windows, run `target\release\vectorcraft.exe`. On Linux, run
`target/release/vectorcraft` from a graphical desktop session. The executable target and some
internal crate names retain the upstream `vectorcraft` identifier for compatibility; distributed
builds use the FigureIDE name.

<details>
<summary><strong>Linux dependencies and packaging</strong></summary>

```sh
sudo apt update
sudo apt install build-essential pkg-config libxkbcommon-dev libxkbcommon-x11-0 libxcb-xkb1 \
  libwayland-dev libx11-dev libxcb1-dev libxcursor-dev libxrandr-dev libxi-dev \
  libfontconfig1-dev libfreetype-dev libgl1-mesa-dev
```

To create the portable archive after building and generating `target/THIRD-PARTY-LICENSES.md` with
`cargo about`, run `packaging/figureide-linux/package.sh`. It writes
`dist/FigureIDE-Linux-x86_64.tar.gz`. Extract the archive and run `./FigureIDE` from its directory.
The archive includes project and dependency license notices. It does not bundle R or Linux system
libraries.

</details>

<details>
<summary><strong>macOS build targets and packaging</strong></summary>

Install Rust and build the target matching the machine. Then create its `.app` bundle and ZIP:

```sh
# Apple Silicon
rustup target add aarch64-apple-darwin
cargo build --locked --release -p vectorcraft --target aarch64-apple-darwin
DIST=dist packaging/figureide-macos/package.sh apple-silicon

# Intel
rustup target add x86_64-apple-darwin
cargo build --locked --release -p vectorcraft --target x86_64-apple-darwin
DIST=dist packaging/figureide-macos/package.sh intel
```

The package includes project, asset, embedded-font, and dependency license notices. Existing native
macOS AppKit menu, dialog, clipboard, window, and CoreText font implementations are used.

</details>

<details>
<summary><strong>Development and release verification</strong></summary>

[Developer guide](docs/development.md) · [Testing policy](docs/r-vector-studio-testing-policy.md) · [Continuous integration](.github/workflows/ci.yml) · [Release workflow](.github/workflows/figureide-multiplatform-release.yml)

[Windows](.github/workflows/rvs-windows-release.yml), [Linux](.github/workflows/figureide-linux-release.yml) and [macOS](.github/workflows/figureide-macos.yml) packages are built separately. Before release, verify project creation, script editing, figure saving, optional R workspace saving, reopening, explicit workspace loading, linked plot reflow and SVG/PDF export.

</details>

## License and attribution

FigureIDE is a modified derivative of the [VectorCraft project](https://github.com/storytold/vectorcraft), created by the ArtCraft team and VectorCraft contributors. VectorCraft copyright and attribution notices are retained. FigureIDE's source is offered under the MIT License or Apache License 2.0, at your option; see [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), and [NOTICE](NOTICE). Third-party dependencies and bundled assets remain under their own licenses, listed in [ASSETS.md](ASSETS.md).

The ArtCraft name and logos are trademarks and are not covered by the source license. FigureIDE is an independent modified project; its name, supplied FigureIDE artwork, and distribution do not imply that ArtCraft sponsors or endorses it. Windows portable ZIPs and macOS app artifacts include both project licenses, attribution notices, dependency license reports, and bundled asset license texts.

Apache-2.0 Section 4(b) separately requires prominent notices in modified files when redistributing under that license; a top-level `NOTICE` does not replace that file-level condition. Preserve upstream copyright notices and check file-level change notices when modifying VectorCraft-derived source.
