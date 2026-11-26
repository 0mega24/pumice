# `;;&` of bash: the items after it are tested too.
case a in a) echo 1;;& b) echo 2;;& [a]) echo 3;& z) echo 4;; a) echo 5;; esac; echo $?
case a in a) false;;& b) echo no;; esac; echo $?
case a in a) ;;& a) false;;& esac; echo $?
case a in b) ;;& a) echo x;;& esac; echo $?
case a in a) echo x;;& $(echo tested >&2; echo a)) echo y;; esac 2>&1
case a in
a) echo one ;\
;& a) echo two ;;&
*) echo three
esac
f() { case a in a) return 4;;& *) echo no;; esac; }; f; echo $?
for i in 1 2; do case a in a) echo $i; continue;;& *) echo no;; esac; done
declare -f f >/dev/null; echo $?
# A matched item with no commands gives 0, also after `;&`.
case a in a) false;;& a) ;; esac; echo $?
case a in a) false;& b) ;; esac; echo $?
case a in a) false;& b) esac; echo $?
case a in a) false;;& b) ;; esac; echo $?
