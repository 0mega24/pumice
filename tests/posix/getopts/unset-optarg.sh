# XCU getopts: OPTARG is unset for an option with no argument and after the last option.
getopts a o -a
echo "${OPTARG-unset}"
getopts a o -a
echo "${OPTARG-unset}"
