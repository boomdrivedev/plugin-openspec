_: {
  settings = {
    # A tracked file no formatter claims and no exclude names fails the
    # check (each-tracked-file-has-a-formatter): a new file type is decided
    # in the change that adds it.
    on-unmatched = "fatal";

    # What no formatter owns, each with its reason
    # (each-tracked-file-has-a-formatter).
    excludes = [
      # Markdown: the README, CLAUDE.md and AGENTS.md are kept by their
      # writers, and no task reads one for its words or its form
      # (no-task-reads-markdown).
      "*.md"
      # Written by devenv in its own layout.
      "*.lock"
      # Lists in gitignore syntax.
      ".gitignore"
      # Empty markers that keep the plugin's empty folders in the tree.
      "**/.gitkeep"
      # A test's answers, kept byte for byte as insta writes them.
      "*.snap"
      # Build outputs and caches.
      "target/**"
      ".devenv/**"
      ".moon/cache/**"
    ];

    formatter = {
      deadnix = {
        pipeline = "nix";
        priority = 1;
      };
      nixfmt = {
        pipeline = "nix";
        priority = 2;
      };
      # shellcheck lints the shell scripts, then shfmt lays them out.
      shellcheck = {
        pipeline = "shell";
        priority = 1;
      };
      shfmt = {
        pipeline = "shell";
        priority = 2;
      };
      # The TOML of .config/, and .prototools, TOML under a name with no
      # extension.
      taplo.includes = [ ".prototools" ];
      # moon's YAML, and .versionrc, YAML under a name with no extension.
      yamlfmt.includes = [ ".versionrc" ];
    };
  };

  programs = {
    deadnix.enable = true;
    nixfmt.enable = true;
    # Rust, by the pinned toolchain's rustfmt (devenv.nix).
    rustfmt = {
      enable = true;
      edition = "2021";
    };
    shellcheck.enable = true;
    shfmt = {
      enable = true;
      indent_size = 2;
    };
    taplo.enable = true;
    yamlfmt = {
      enable = true;
      settings.formatter = {
        type = "basic";
        retain_line_breaks_single = true;
      };
    };
  };
}
