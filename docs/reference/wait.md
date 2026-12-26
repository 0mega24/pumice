# wait

`wait [pid|job...]`

Waits for each background job, or for the ones named, and exits with the status of the last one named, or 0.

## Examples

```console
$ (exit 3) & wait $!; echo $?
3
```
