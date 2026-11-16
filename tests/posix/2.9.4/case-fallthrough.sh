# XCU 2.9.4.1: ;& continues into the next list (POSIX.1-2024).
case a in
  a) echo one ;&
  b) echo two ;;
  c) echo three ;;
esac
