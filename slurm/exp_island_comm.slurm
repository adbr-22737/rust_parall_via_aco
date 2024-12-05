#!/bin/bash

#SBATCH --job-name=island_comm
#SBATCH --output=exp_island_comm.out
#SBATCH --error=exp_island_comm.err
#SBATCH --nodes=1
#SBATCH --exclusive
#SBATCH --partition=parcio 
#SBATCH --constraint=epyc4


srun hostname
srun nproc

for INSTANCE in eil51 kroA100 d198 lin318 
do

mkdir -p measurements/island_comm_std/${INSTANCE}


for t in 1 8 16 24 
do
for freq in 10 30 50 70 100 200
do
for k in 0 1 2 3 4 5 6 7 8 9
do

srun --ntasks=1 --cpus-per-task=${t} --threads-per-core=1 ./rust_parall_via_aco -p island std $t -f 100 $freq ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > measurements/island_comm_std/${INSTANCE}/island-comm_std_par-${t}_${INSTANCE}_${freq}_${k}.csv

done

done
done

done
