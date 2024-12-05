#!/bin/bash

#SBATCH --job-name=cellular_seq
#SBATCH --output=exp_cellular_seq.out
#SBATCH --error=exp_cellular_seq.err
#SBATCH --nodes=1
#SBATCH --exclusive
#SBATCH --partition=parcio 
#SBATCH --constraint=epyc4


srun hostname
srun nproc

METHOD=cellular

for INSTANCE in eil51 kroA100 d198 lin318 
do

ALGO=seq
#do

mkdir -p measurements/${METHOD}/${INSTANCE}/${ALGO}

# on partition parcio, since I want threads-per-core=1, "only" 24 cores are available
#for t in 1 2 4 6 8 10 16 18 24 #26 32 34 40 42 48
#do
for k in 0 1 2 3 4 5 6 7 8 9
do
srun --ntasks=1 --threads-per-core=1 ./rust_parall_via_aco -p $METHOD std 1 -n 60 ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > measurements/${METHOD}/${INSTANCE}/${ALGO}/${METHOD}_${ALGO}_${INSTANCE}_${k}.csv
done
#done

#done

done

