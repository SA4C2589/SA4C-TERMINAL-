_sa() {
  local cur="${COMP_WORDS[COMP_CWORD]}" prev="${COMP_WORDS[COMP_CWORD-1]}"
  local cmds="install remove purge update upgrade full-upgrade search info list files which deps rdeps clean history snapshot rollback lock verify profile mirrors doctor self-update ask edit version help"
  case "$prev" in
    sa) COMPREPLY=($(compgen -W "$cmds" -- "$cur")) ;;
    profile) COMPREPLY=($(compgen -W "list show install" -- "$cur")) ;;
    mirrors) COMPREPLY=($(compgen -W "list set add test fastest" -- "$cur")) ;;
    snapshot) COMPREPLY=($(compgen -W "create list rollback" -- "$cur")) ;;
    install|show) [[ $prev == show ]] || COMPREPLY=($(compgen -W "$(apt-cache pkgnames "$cur" 2>/dev/null | head -n 200)" -- "$cur")) ;;
  esac
}
complete -F _sa sa
