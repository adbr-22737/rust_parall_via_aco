#!/bin/bash

for i in lin318
do

cd $i

python3 ../../../../visuals/visualize_callbacks.py plot-stats-parall-many-summary *parcio-epyc4*csv
eog *svg

cd ..

done
