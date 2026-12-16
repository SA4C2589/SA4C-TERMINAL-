# SA4C login hook
case ":$PATH:" in *":@PREFIX@/bin:"*) ;; *) export PATH="@PREFIX@/bin:$PATH" ;; esac
if [ -z "$EDITOR" ] && [ -x "@PREFIX@/bin/sae" ]; then export EDITOR=sae VISUAL=sae; fi
if [ -n "$PS1" ] && [ ! -f "$HOME/.sa4c_welcomed" ]; then
  echo "Welcome to SA4C.  Try:  sa doctor  |  sa edit file  |  sa profile list  |  sa help"
  : > "$HOME/.sa4c_welcomed" 2>/dev/null
fi
