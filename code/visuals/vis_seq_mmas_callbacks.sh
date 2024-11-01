#!/bin/bash

if [ $# -ge 1 ]; then

INSTANCE=$1

for i in alpha,alpha beta,beta evaporation,evap numants,nants numcandidates,ncandidates
do
IFS=","
set -- $i
echo "python3 visualize_callbacks.py plot-callbacks-many --addname=${INSTANCE} --variable=$1 --folder=../measurements/seq_mmas/${INSTANCE}/$2 ../measurements/seq_mmas/${INSTANCE}/${2}/*csv"
python3 visualize_callbacks.py plot-callbacks-many --addname=${INSTANCE} --variable=$1 --folder=../measurements/seq_mmas/${INSTANCE}/$2 ../measurements/seq_mmas/${INSTANCE}/${2}/*csv
done

else 
echo "You need to give this script a TSPLIB instance (without .tsp)"
fi