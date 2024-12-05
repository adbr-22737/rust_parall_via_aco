#!/bin/bash

for m in cellular pir island
do

cd ${m}

mkdir -p summary_perf

python3 ../extract_perf_data.py $(find . -name perf_*out)

cd summary_perf

for f in summary_perf_*csv
do
python3 ../../plot_summary_perf.py $f
done

eog d198/*svg

cd ../..
done
