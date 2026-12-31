# FigureIDE v0.3.2

## 주요 변경 사항

- Graph에서 여러 그래프를 연속으로 추가하고, Panels → Arrange에서 열 수를 선택해 정렬할 수 있습니다.
- Panels → Style all에서 활성 아트보드의 글꼴, 패널 문자, 내부 축 위치를 함께 조정할 수 있습니다. 축과 그래프 글꼴에는 연결된 ggplot이 필요합니다.
- 프로젝트에 저장한 R 작업공간을 Graph에서 복원할 수 있습니다. 신뢰할 수 있는 프로젝트에서만 사용하세요.
- Source에서 스크립트 폴더로 이동하고, Console에서 긴 메시지를 확인하고, Data Viewer에서 셀 값을 복사할 수 있습니다.

## 업데이트 안내

Windows v0.3.0 이하에서는 이전 업데이트 도구가 정상 ZIP 경로를 거부할 수 있습니다. 작업과 R 객체를 저장한 뒤 앱을 종료하세요. 아래 Assets에서 `FigureIDE-v0.3.2-Windows-x64.zip`과 `SHA256SUMS`를 받아 확인한 뒤 쓰기 가능한 새 폴더에 압축을 풀고 `FigureIDE.exe`를 실행하세요. 기존 설치 폴더는 프로젝트가 정상적으로 열릴 때까지 보관하세요. v0.3.1의 지원되는 포터블 설치에서는 앱 내 업데이트를 사용할 수 있습니다.

## What's new

- Keep the plot list open while adding graphs. Arrange linked panels in columns and undo a layout change in one step.
- Use **Graph → Panels → Style all** to set fonts, label styles and inner axis offsets across the active artboard. Graph fonts and axis settings require connected ggplots. Panel letters remain editable offline.
- Restore a saved R workspace from a trusted project, zoom plot previews, switch to the active script folder, read long console messages and copy individual table cells.

## Installation

Save your work and R objects first. Verify the archive against `SHA256SUMS`. Install R and R packages separately.

- **Windows x64** users on v0.3.0 or earlier should update manually once. Extract `FigureIDE-v0.3.2-Windows-x64.zip` into a new writable folder and run `FigureIDE.exe`. Keep the old folder until you verify your projects. Supported v0.3.1 portable installations can use the in-app updater.
- **Linux x86_64** is experimental. Extract `FigureIDE-v0.3.2-Linux-x86_64.tar.gz` and run `./FigureIDE`.
- **macOS** users should extract `FigureIDE-v0.3.2-macOS-AppleSilicon.zip` or `FigureIDE-v0.3.2-macOS-Intel.zip` and move FigureIDE.app to Applications. These builds are ad-hoc signed and not notarized.
