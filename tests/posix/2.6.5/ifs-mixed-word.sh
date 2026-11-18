# XCU 2.6.5: text next to an expansion joins the first and the last field.
IFS=:
x=b:c
printf '[%s]' a$x.d; echo
