# getopts

`getopts optstring name [argument...]`

Puts the next option of the arguments, or of the positional parameters, in `name`, and its value in `OPTARG`; exits 1 after the last option. A letter in `optstring` with `:` after it takes a value; a `:` first makes errors silent.

## Examples

```console
$ set -- -a -b x; while getopts ab: o; do echo $o${OPTARG:+=$OPTARG}; done
a
b=x
```
