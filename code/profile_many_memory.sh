#!/bin/bash

ALGO=cgms

for INSTANCE in eil51 kroA100 d198 lin318
do
FOLDER=memory_profiling/${INSTANCE}
mkdir -p $FOLDER

for LIB in std rayon-simple rayon-flattened ssp
do

for NTHREADS in 0 2 4 6
do
bash profile_memory.sh ./rust_parall_via_aco -p $ALGO $LIB $NTHREADS ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > ${FOLDER}/memprof_${ALGO}_${LIB}-${NTHREADS}_${INSTANCE}.out
done

done

done
