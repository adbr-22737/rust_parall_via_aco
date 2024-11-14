#!/bin/bash

#SBATCH --job-name=pir_mmas
#SBATCH --output=exp_pir_all.out
#SBATCH --error=exp_pir_all.err
#SBATCH --nodes=1
#SBATCH --exclusive
#SBATCH --partition=parcio 
#SBATCH --constraint=epyc4


srun hostname
srun nproc

for INSTANCE in eil51 kroA100 d198 lin318 
do

mkdir -p measurements/pir/${INSTANCE}/seq
mkdir -p measurements/pir/${INSTANCE}/std
mkdir -p measurements/pir/${INSTANCE}/scoped
mkdir -p measurements/pir/${INSTANCE}/rayon
mkdir -p measurements/pir/${INSTANCE}/ssp
mkdir -p measurements/pir/${INSTANCE}/tokio

#serial first

for k in 0 1 2 3 4 5 6 7 8 9
do
srun ./rust_parall_via_aco ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > measurements/pir/${INSTANCE}/seq/pir_seq_${INSTANCE}_${k}.csv
done

# pir next

for ALGO in std scoped rayon ssp tokio
do

# on partition parcio, since I want threads-per-core=1, "only" 24 cores are available
for t in 1 2 4 6 8 10 16 18 24 #26 32 34 40 42 48
do
for k in 0 1 2 3 4 5 6 7 8 9
do
srun --ntasks=1 --cpus-per-task=${t} --threads-per-core=1 ./rust_parall_via_aco -p pir $ALGO $t ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > measurements/pir/${INSTANCE}/${ALGO}/pir_${ALGO}_par-${t}_${INSTANCE}_${k}.csv
done
done

done

done

