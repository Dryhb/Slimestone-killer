ulimit -v 6000000
CAP=1000000 timeout 595 taskset -c 5-9 target/release/once 500 5 17 12 1 o_once5 > once5.txt 2>&1
FILL=1 CAP=1000000 timeout 595 taskset -c 5-9 target/release/once 500 5 17 12 2 o_once6 > once6.txt 2>&1
