#!/bin/bash

FOLDER=local-perf
METHOD=cellular
TO_RECORD=branches,branch-misses,cache-misses,cache-references,cycles,instructions,stalled-cycles-backend,stalled-cycles-frontend,context-switches,cpu-migrations,cpu-clock,page-faults,task-clock,duration_time,user_time,system_time

# first try: always using 60 ants
for ALGO in std rayon tokio ssp-split ssp-checked ssp-unchecked-simple ssp-unchecked
do

for INSTANCE in eil51 kroA100 d198 lin318 
do

mkdir -p ${FOLDER}/${METHOD}/${INSTANCE}/${ALGO}

# 24 threads not possible with std because 60 ants in 6x10 grid and can't divide in 24 equal regions
# only 6 cores on my machine

for t in 0 1 2 3 4 5 6 #10 12 15 20 #24
do

for k in 0 1 2 3 4 #5 6 7 8 9
do
perf stat -e $TO_RECORD -o ${FOLDER}/${METHOD}/${INSTANCE}/${ALGO}/perf_${METHOD}_${ALGO}_par-${t}_${INSTANCE}_${k}.out ./rust_parall_via_aco -n 60 -p $METHOD $ALGO $t ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > ${FOLDER}/${METHOD}/${INSTANCE}/${ALGO}/bench_${METHOD}_${ALGO}_par-${t}_${INSTANCE}_${k}.csv
done
done

done

done

# adjust privileges
chown -R adrian:adrian local-perf

