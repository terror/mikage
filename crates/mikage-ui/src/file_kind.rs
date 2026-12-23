#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum FileKind {
  Code,
  Generated,
  Mock,
  Test,
}

impl FileKind {
  const CLASS_EXTENSIONS: [&'static str; 9] = [
    "java", "kt", "kts", "scala", "groovy", "cs", "php", "swift", "m",
  ];

  const CLASS_STEMS: [&'static str; 3] = ["Test", "Tests", "Spec"];

  const GENERATED_DIRS: [&'static str; 3] =
    ["__generated__", "_generated", "generated"];

  const GENERATED_FILES: [&'static str; 26] = [
    ".terraform.lock.hcl",
    "bun.lock",
    "bun.lockb",
    "cargo.lock",
    "composer.lock",
    "deno.lock",
    "flake.lock",
    "gemfile.lock",
    "go.sum",
    "go.work.sum",
    "gradle.lockfile",
    "mix.lock",
    "module.bazel.lock",
    "npm-shrinkwrap.json",
    "package-lock.json",
    "package.resolved",
    "packages.lock.json",
    "pdm.lock",
    "pipfile.lock",
    "pixi.lock",
    "pnpm-lock.yaml",
    "podfile.lock",
    "poetry.lock",
    "pubspec.lock",
    "uv.lock",
    "yarn.lock",
  ];

  const GENERATED_INFIXES: [&'static str; 2] = [".generated.", ".gen."];

  const GENERATED_SUFFIXES: [&'static str; 35] = [
    ".g.dart",
    ".freezed.dart",
    ".designer.cs",
    ".g.cs",
    ".g.i.cs",
    ".pb.go",
    ".pb.gw.go",
    ".pb.swift",
    ".grpc.swift",
    ".pb.dart",
    ".pbgrpc.dart",
    ".pbenum.dart",
    ".pbjson.dart",
    ".pbserver.dart",
    "_pb2.py",
    "_pb2.pyi",
    "_pb2_grpc.py",
    "_pb2_grpc.pyi",
    "_pb.js",
    "_pb.ts",
    "_pb.d.ts",
    ".pb-c.c",
    ".pb-c.h",
    ".pb.cc",
    ".pb.h",
    ".min.js",
    ".min.css",
    ".js.map",
    ".cjs.map",
    ".mjs.map",
    ".jsx.map",
    ".d.ts.map",
    ".d.cts.map",
    ".d.mts.map",
    ".css.map",
  ];

  const MOCK_DIRS: [&'static str; 10] = [
    "__fixtures__",
    "__mocks__",
    "__snapshots__",
    "fakes",
    "fixture",
    "fixtures",
    "mock",
    "mocks",
    "stubs",
    "testdata",
  ];

  const MOCK_PREFIXES: [&'static str; 8] = [
    "Mock", "mock", "Fixture", "fixture", "Stub", "stub", "Fake", "fake",
  ];

  const MOCK_STEMS: [&'static str; 8] = [
    ".mock",
    ".mocks",
    ".fixture",
    ".fixtures",
    ".stub",
    ".stubs",
    ".fake",
    ".fakes",
  ];

  const SCRIPTS: [&'static str; 12] = [
    "js", "ts", "jsx", "tsx", "cjs", "cts", "cjsx", "ctsx", "mjs", "mts",
    "mjsx", "mtsx",
  ];

  const SCRIPT_STEMS: [&'static str; 4] =
    [".test-d", ".spec-d", ".cy", ".story"];

  const STANDALONE: [&'static str; 8] =
    ["js", "ts", "cjs", "cts", "mjs", "mts", "jsx", "tsx"];

  const TEST_DIRS: [&'static str; 9] = [
    "__tests__",
    "__test__",
    "cypress",
    "e2e",
    "evals",
    "spec",
    "specs",
    "test",
    "tests",
  ];

  const TEST_FILES: [&'static str; 3] = ["tests.py", "tests.rs", "conftest.py"];

  const TEST_STEMS: [&'static str; 8] = [
    ".test", ".spec", ".e2e", ".eval", ".stories", "_test", "_tests", "_spec",
  ];

  const TEST_SUFFIXES: [&'static str; 3] =
    [".tftest.hcl", ".tftest.json", ".bats"];

  fn generated_name(name: &str) -> bool {
    Self::GENERATED_FILES.contains(&name)
      || name.starts_with("zz_generated.")
      || Self::GENERATED_INFIXES
        .iter()
        .any(|infix| name.contains(infix))
      || Self::GENERATED_SUFFIXES
        .iter()
        .any(|suffix| name.ends_with(suffix))
  }

  fn mock_name(name: &str, folded: &str) -> bool {
    Self::split(folded).is_some_and(|(stem, extension)| {
      extension == "snap"
        || Self::MOCK_STEMS.iter().any(|mock| stem.ends_with(mock))
    }) || Self::MOCK_PREFIXES.iter().any(|prefix| {
      name.strip_prefix(prefix).is_some_and(|rest| {
        [Some(rest), rest.strip_prefix('s')]
          .into_iter()
          .flatten()
          .any(|rest| {
            rest.chars().next().is_none_or(|c| {
              matches!(c, '-' | '_' | '.') || c.is_ascii_uppercase()
            })
          })
      })
    })
  }

  pub(crate) fn of(path: &str) -> Self {
    let (dirs, name) = path.rsplit_once('/').unwrap_or(("", path));

    let dirs = dirs
      .split('/')
      .map(str::to_ascii_lowercase)
      .collect::<Vec<String>>();

    let within =
      |set: &[&str]| dirs.iter().any(|dir| set.contains(&dir.as_str()));

    let folded = name.to_ascii_lowercase();

    if Self::generated_name(&folded) || within(&Self::GENERATED_DIRS) {
      Self::Generated
    } else if Self::mock_name(name, &folded) || within(&Self::MOCK_DIRS) {
      Self::Mock
    } else if Self::test_name(name, &folded) || within(&Self::TEST_DIRS) {
      Self::Test
    } else {
      Self::Code
    }
  }

  fn split(name: &str) -> Option<(&str, &str)> {
    name
      .rsplit_once('.')
      .filter(|(_, extension)| !extension.is_empty())
  }

  pub(crate) fn test(self) -> bool {
    matches!(self, Self::Mock | Self::Test)
  }

  fn test_name(name: &str, folded: &str) -> bool {
    Self::TEST_FILES.contains(&folded)
      || Self::TEST_SUFFIXES
        .iter()
        .any(|suffix| folded.ends_with(suffix))
      || folded
        .strip_prefix("test_")
        .and_then(|rest| rest.strip_suffix(".py"))
        .is_some_and(|middle| !middle.is_empty())
      || Self::split(folded).is_some_and(|(stem, extension)| {
        Self::TEST_STEMS.iter().any(|test| stem.ends_with(test))
          || matches!(stem, "vitest.setup" | "jest.setup")
          || Self::SCRIPTS.contains(&extension)
            && Self::SCRIPT_STEMS.iter().any(|test| stem.ends_with(test))
          || Self::STANDALONE.contains(&extension)
            && matches!(stem, "test" | "spec")
      })
      || Self::split(name).is_some_and(|(stem, extension)| {
        Self::CLASS_EXTENSIONS.contains(&extension)
          && Self::CLASS_STEMS.iter().any(|test| stem.ends_with(test))
      })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn of() {
    #[track_caller]
    fn case(path: &str, expected: FileKind) {
      assert_eq!(FileKind::of(path), expected);
    }

    case("foo.rs", FileKind::Code);
    case("src/Latest.java", FileKind::Code);
    case("src/Mockup.ts", FileKind::Code);
    case("src/test_.py", FileKind::Code);
    case("src/contest.ts", FileKind::Code);
    case("src/foo.test.", FileKind::Code);

    case("Cargo.lock", FileKind::Generated);
    case("tests/Cargo.lock", FileKind::Generated);
    case("zz_generated.foo.go", FileKind::Generated);
    case("src/foo.generated.test.ts", FileKind::Generated);
    case("src/foo.GEN.ts", FileKind::Generated);
    case("src/foo_pb2_grpc.pyi", FileKind::Generated);
    case("dist/foo.d.mts.map", FileKind::Generated);
    case("dist/foo.css.map", FileKind::Generated);
    case("src/Generated/foo.rs", FileKind::Generated);

    case("src/foo.snap", FileKind::Mock);
    case("src/foo.mocks.ts", FileKind::Mock);
    case("src/MockClock.ts", FileKind::Mock);
    case("src/mocks.ts", FileKind::Mock);
    case("src/fake", FileKind::Mock);
    case("src/stub-foo.rs", FileKind::Mock);
    case("tests/fixtures/foo.json", FileKind::Mock);
    case("src/TestData/foo.rs", FileKind::Mock);

    case("src/foo.test.ts", FileKind::Test);
    case("src/foo.Spec.tsx", FileKind::Test);
    case("src/foo.test-d.mts", FileKind::Test);
    case("src/foo.cy.jsx", FileKind::Test);
    case("src/foo_test.go", FileKind::Test);
    case("src/test_foo.py", FileKind::Test);
    case("src/tests.rs", FileKind::Test);
    case("infra/foo.tftest.hcl", FileKind::Test);
    case("conftest.py", FileKind::Test);
    case("vitest.setup.ts", FileKind::Test);
    case("bin/foo.bats", FileKind::Test);
    case("src/FooTests.java", FileKind::Test);
    case("spec.mjs", FileKind::Test);
    case("crates/foo/tests/bar.rs", FileKind::Test);
    case("E2E/foo.ts", FileKind::Test);
  }
}
