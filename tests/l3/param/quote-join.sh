a=('a b' c); q=${(q)a}; eval "set -- $q"; echo $#
