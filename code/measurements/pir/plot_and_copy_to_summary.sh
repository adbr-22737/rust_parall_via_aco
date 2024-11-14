#!/bin/bash

for i in eil51 kroA100
do

mkdir -p summary/$i

cd $i

for a in rayon scoped ssp std tokio
do 

cd $a

python3 ../../../../visuals/visualize_callbacks.py plot-stats-parall *par*csv ../seq/*seq*csv
eog *svg

cp pir-data*csv ../../summary/${i}/pir-data_${a}_parcio-epyc4_${i}.csv

cd ..

done

cd ..

done
