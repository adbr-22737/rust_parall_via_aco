#!/bin/bash

echo "algo lib nthreads instance peak-snap time(i) total(B) useful-heap(B) extra-heap(B) stacks(B)"

for f in $(find . -name "tm_*txt")
do
bash extract_peak.sh $f
done
