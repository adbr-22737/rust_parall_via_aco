#!/bin/bash

for m in island pir
do

cd ${m}/summary

for i in eil51 kroA100 d198 lin318
do

cd $i

python3 ../../../../visuals/visualize_callbacks.py plot-stats-parall-many-summary *parcio-epyc4*csv
eog *svg

cd ..

done

cd ../..

done
