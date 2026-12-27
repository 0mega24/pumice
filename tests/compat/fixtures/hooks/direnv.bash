
_direnv_hook() {
  local previous_exit_status=$?;
  local previous_sigint_trap="$(trap -p SIGINT)";
  vars="$(direnv export bash)";
  trap -- '' SIGINT;
  eval "$vars";
  eval "${previous_sigint_trap:-trap - SIGINT}";
  return $previous_exit_status;
};
if [[ ${BLE_VERSION-} ]] && (( _ble_version >= 400 )); then
  blehook PRECMD!="_direnv_hook"
elif [[ ";${PROMPT_COMMAND[*]:-};" != *";_direnv_hook;"* ]]; then
  if [[ "$(declare -p PROMPT_COMMAND 2>&1)" == "declare -a"* ]]; then
    PROMPT_COMMAND=(_direnv_hook "${PROMPT_COMMAND[@]}")
  else
    PROMPT_COMMAND="_direnv_hook${PROMPT_COMMAND:+;$PROMPT_COMMAND}"
  fi
fi
