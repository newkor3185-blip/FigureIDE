# FigureIDE v0.3.1

## 기존 Windows 사용자는 이번에 한 번 수동으로 업데이트해 주세요

v0.3.0 이하의 내장 업데이트 도구는 ZIP 안의 정상적인 경로를 거부할 수 있습니다. 다운로드와 검증이 끝난 뒤 설치가 실패했다면 아래 절차로 업데이트하세요.

1. R 세션에서 필요한 객체를 파일로 저장하고, 스크립트와 문서를 저장한 뒤 FigureIDE를 종료하세요.
2. 이 릴리스의 **Assets**에서 `FigureIDE-v0.3.1-Windows-x64.zip`과 `SHA256SUMS`를 다운로드하세요. ZIP의 SHA-256이 해당 항목과 일치하는지 확인하세요.
3. 쓰기 권한이 있는 새 폴더에 압축을 풀고 그 안의 `FigureIDE.exe`를 실행하세요. 기존 폴더에 덮어쓰지 마세요.
4. 버전이 0.3.1인지 확인하고 프로젝트가 정상적으로 열리는지 확인하세요. 기존 폴더 안에 저장한 작업 파일은 따로 옮기고 바로가기도 새 실행 파일로 변경하세요.

이후 지원되는 Windows 포터블 설치에서는 앱에서 업데이트를 확인하고 설치를 승인할 수 있습니다.

## One-time manual update for existing Windows users

The updater in v0.3.0 and earlier may reject valid paths in the ZIP even after verification succeeds. Install v0.3.1 manually once to get the corrected updater.

1. Save your R objects, scripts and documents, then quit FigureIDE.
2. Download `FigureIDE-v0.3.1-Windows-x64.zip` and `SHA256SUMS` from **Assets** below. Compare the ZIP's SHA-256 with its entry in the checksum file.
3. Extract into a **new writable folder** and run the new `FigureIDE.exe`. Keep the old folder intact.
4. Confirm version 0.3.1, check your projects, move any work stored in the old folder and update your shortcuts.

Future updates on supported portable Windows installs can be installed from the app with your confirmation.

## What's changed

- Ctrl+Enter sends short commands directly to the persistent R session. Large scripts still use file transfer. Windows also processes keyboard shortcuts with less display delay.
- Stop and Esc interrupt ordinary R calculations while preserving the session when R accepts the interrupt. Force Stop ends the process and discards unsaved in-memory objects.
- Console output and data previews use bounded buffers and pages. SingleCellExperiment previews show the first supported matrix or sparse matrix assay.
- Desktop update checks run hourly while the app is open, retry after 15 minutes on failure and remind you after 24 hours if you choose **Later**. Windows portable updates now handle nested license paths and restart from a staged installation.

## Other platforms

- **Linux x86_64** remains experimental. Extract `FigureIDE-v0.3.1-Linux-x86_64.tar.gz` and run `./FigureIDE`. Automatic replacement requires a supported portable directory with a writable parent.
- **macOS** users should download `FigureIDE-v0.3.1-macOS-AppleSilicon.zip` or `FigureIDE-v0.3.1-macOS-Intel.zip` for their processor and move FigureIDE.app to Applications. Installation is manual. The applications are ad-hoc signed and not notarized.
- R and R packages are installed separately. Verify your platform archive against `SHA256SUMS` before extracting it.
