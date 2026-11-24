set -- ab cd; printf '<%s>\n' ${(j:,:)@} ${(U)*}
