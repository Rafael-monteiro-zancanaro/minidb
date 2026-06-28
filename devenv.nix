{
  pkgs,
  lib,
  config,
  ...
}:
{
  # https://devenv.sh/languages/
  languages.rust = {
    enable = true;
  };

  packages = with pkgs; [
    lldb
  ];

  # See full reference at https://devenv.sh/reference/options/
}
