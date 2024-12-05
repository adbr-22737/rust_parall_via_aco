#!/bin/bash

#SBATCH --job-name=island_mmas
#SBATCH --output=exp_island_all.out
#SBATCH --error=exp_island_all.err
#SBATCH --nodes=1
#SBATCH --exclusive
#SBATCH --partition=parcio 
#SBATCH --constraint=epyc4


srun hostname
srun nproc

METHOD=island

for INSTANCE in eil51 kroA100 d198 lin318 
do

for ALGO in tokio
do

mkdir -p measurements/${METHOD}/${INSTANCE}/${ALGO}

# on partition parcio, since I want threads-per-core=1, "only" 24 cores are available
for t in 1 2 4 6 8 10 16 18 24 #26 32 34 40 42 48
do
for k in 0 1 2 3 4 5 6 7 8 9
do
srun --ntasks=1 --cpus-per-task=${t} --threads-per-core=1 ./rust_parall_via_aco -p $METHOD $ALGO $t ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > measurements/${METHOD}/${INSTANCE}/${ALGO}/${METHOD}_${ALGO}_par-${t}_${INSTANCE}_${k}.csv
done
done

done

done

