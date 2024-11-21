#!/bin/bash

for i in eil51 kroA100 d198 lin318
do

mkdir -p summary/$i

cd $i

for a in ssp tokio-std
do 

cd $a

python3 ../../../../visuals/visualize_callbacks.py plot-stats-parall island*csv 
eog *svg

cp parall-summary*csv ../../summary/${i}/island-data_${a}_parcio-epyc4_${i}.csv

cd ..

done

cd ..

done
