# FigureIDE v0.3.3

## 주요 변경 사항

- **Graph → Panels → Style all**에서 값을 편집할 때 팝업이 닫히던 문제를 수정했습니다.
- **Edit plot**에서 연결된 ggvenn 그림의 집합 이름과 영역 값의 글꼴, 크기, 색상을 따로 조절할 수 있습니다. 채우기, 투명도, 윤곽선, 개수와 백분율 표시도 바꿀 수 있습니다. 글자가 겹치면 개수만 표시해 보세요.
- 작은 패널에 연결한 ggplot의 기본 글자 크기는 최소 6pt, 표시되는 축과 눈금선 두께는 최소 0.5pt로 조정합니다. 기본 점 크기는 4pt로 설정하고 직접 지정하거나 데이터에 매핑한 점 크기는 유지합니다. 그림을 축소했다면 최종 인쇄 크기에서 다시 확인하세요.

## 업데이트 안내

작업과 R 객체를 저장하세요. Windows v0.3.0 이하에서는 처음 한 번 수동 업데이트가 필요합니다. 앱을 종료하고 Assets에서 `FigureIDE-v0.3.3-Windows-x64.zip`과 `SHA256SUMS`를 받아 해시를 확인하세요. 쓰기 가능한 새 폴더에 압축을 풀고 `FigureIDE.exe`를 실행하세요. 프로젝트가 정상적으로 열릴 때까지 기존 폴더를 보관하세요. 지원되는 v0.3.1 및 v0.3.2 포터블 설치에서는 앱 내 업데이트를 사용할 수 있습니다. R과 ggvenn 등 패키지는 별도로 설치하세요.

## What's new

- **Graph → Panels → Style all** stays open when you edit a value.
- In **Edit plot**, style set names and region values independently for linked ggvenn plots. Adjust fills, opacity and outlines, and choose counts, percentages or both. Try counts alone if labels overlap.
- Compact linked ggplots default to at least 6 pt text and 0.5 pt visible axes and ticks. Points default to a nominal 4 pt unless explicitly sized or mapped to data. Check final print dimensions after scaling.

## Installation

Save your work and R objects first. Verify the archive against `SHA256SUMS`. Install R and packages such as ggvenn separately.

- **Windows x64** users on v0.3.0 or earlier should update manually once. Close the app, extract `FigureIDE-v0.3.3-Windows-x64.zip` into a new writable folder and run `FigureIDE.exe`. Keep the old folder until you verify your projects. Supported v0.3.1 and v0.3.2 portable installations can use the in-app updater.
- **Linux x86_64** is experimental. Extract `FigureIDE-v0.3.3-Linux-x86_64.tar.gz` and run `./FigureIDE`.
- **macOS** users should extract `FigureIDE-v0.3.3-macOS-AppleSilicon.zip` or `FigureIDE-v0.3.3-macOS-Intel.zip` and move FigureIDE.app to Applications. These builds are ad-hoc signed and not notarized.
