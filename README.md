# Universal Archiver

크로스 플랫폼 압축 도구. 사람과 AI 모두 사용 가능.

## 특징

- **AI-friendly CLI**: `--json` 출력, 명확한 help, 비대화형
- **멀티코어**: zstd / rayon 병렬 처리
- **주요 포맷**: zip, tar.zst, tar.gz 등 (확장 가능)
- **SFX**: Windows/Linux 자체 추출 실행파일 지원 (추가 예정)
- **보안**: AES 암호화, path traversal 방지 (추가 예정)
- **UI**: Flutter 드래그 앤 드롭 (모바일/데스크톱)
- **다국어**: 지원 예정

## 빠른 시작 (CLI)

### 요구사항
- Rust (https://rustup.rs)

### 빌드
```bash
cargo build --release
```

### 사용 예
```bash
# 압축
./target/release/universal-archiver compress ./myfolder -o archive.zip --format zip --level 9 --json

# 해제
./target/release/universal-archiver extract archive.zip -o ./out --json

# 목록
./target/release/universal-archiver list archive.tar.zst --json
```

## 구조

- `src/` : Rust CLI 코어
- `ui/` : Flutter UI (추가 예정)
- README.md

## 다음 단계

1. `cargo build --release`
2. 노트북에서 테스트
3. Flutter UI 추가
4. SFX 모듈 구현

민키가 로컬에서 받아서 실행하면 돼.  
클론 후 빌드하면 바로 써볼 수 있어.

Made with love for minki.
