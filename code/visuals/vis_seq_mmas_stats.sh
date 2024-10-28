#!/bin/bash

for i in alpha,alpha beta,beta evaporation,evap numants,nants numcandidates,ncandidates
do
IFS=","
set -- $i
echo "python3 visualize_callbacks.py plot-stats-many --addname=kroA100 --variable=$1 --folder=../measurements/seq_mmas/kroA100/$2 ../measurements/seq_mmas/kroA100/${2}/*csv"
python3 visualize_callbacks.py plot-stats-many --addname=kroA100 --variable=$1 --folder=../measurements/seq_mmas/kroA100/$2 ../measurements/seq_mmas/kroA100/${2}/*csv
done