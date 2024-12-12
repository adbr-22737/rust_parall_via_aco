#!/bin/bash

for m in cellular
do

cd $m

if [ $m == cellular ]; then
MTMC=False
else
MTMC=True
fi

for i in eil51 kroA100 d198 lin318
do

mkdir -p summary/$i

cd $i

for a in std rayon tokio ssp-split ssp-unchecked ssp-checked ssp-unchecked-simple
do

cd $a

python3 ../../../../visuals/visualize_callbacks.py plot-stats-parall --more_threads_more_colonies=${MTMC} bench*csv 
#eog *svg

cp parall-summary*csv ../../summary/${i}/${m}-data_${a}_parcio-epyc4_${i}.csv

cd ..

done

cd ..

done

cd ..

done
