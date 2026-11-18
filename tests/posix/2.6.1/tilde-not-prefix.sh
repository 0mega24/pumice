# XCU 2.6.1: a quoted or expanded part after the tilde stops the expansion.
HOME=/h
v=x
echo ~"" ~'' ~\root ~$v a~ ~"/a" ~/"a" x=~
echo ~/$v
