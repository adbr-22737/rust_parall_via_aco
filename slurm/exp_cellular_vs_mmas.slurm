#!/bin/bash

#SBATCH --job-name=cellular_vs_mmas
#SBATCH --output=exp_cellular_vs_mmas.out
#SBATCH --error=exp_cellular_vs_mmas.err
#SBATCH --nodes=1
#SBATCH --exclusive
#SBATCH --partition=parcio 
#SBATCH --constraint=epyc4


srun hostname
srun nproc

METHOD=cellular-vs-mmas

for INSTANCE in eil51 kroA100 d198 lin318 
do

ALGO=cellular-default-a-b-5

mkdir -p measurements/${METHOD}/${INSTANCE}/${ALGO}

for k in 0 1 2 3 4 5 6 7 8 9
do
srun --ntasks=1 --threads-per-core=1 ./rust_parall_via_aco -p cellular std 1 -a 5 -b 5 ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > measurements/${METHOD}/${INSTANCE}/${ALGO}/${METHOD}_${ALGO}_${INSTANCE}_${k}.csv
done

#ALGO=mmas-default

#mkdir -p measurements/${METHOD}/${INSTANCE}/${ALGO}

#for k in 0 1 2 3 4 5 6 7 8 9
#do
#srun --ntasks=1 --threads-per-core=1 ./rust_parall_via_aco ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > measurements/${METHOD}/${INSTANCE}/${ALGO}/${METHOD}_${ALGO}_${INSTANCE}_${k}.csv
#done


# nice ant numbers
for ants in 12 60 120
do

ALGO=cellular-${ants}-a-b-5

mkdir -p measurements/${METHOD}/${INSTANCE}/${ALGO}

for k in 0 1 2 3 4 5 6 7 8 9
do
srun --ntasks=1 --threads-per-core=1 ./rust_parall_via_aco -p cellular std 1 -n ${ants} -a 5 -b 5 ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > measurements/${METHOD}/${INSTANCE}/${ALGO}/${METHOD}_${ALGO}_${INSTANCE}_${k}.csv
done

#ALGO=mmas-${ants}

#mkdir -p measurements/${METHOD}/${INSTANCE}/${ALGO}

#for k in 0 1 2 3 4 5 6 7 8 9
#do
#srun --ntasks=1 --threads-per-core=1 ./rust_parall_via_aco -n ${ants} ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > measurements/${METHOD}/${INSTANCE}/${ALGO}/${METHOD}_${ALGO}_${INSTANCE}_${k}.csv
#done


done


done

