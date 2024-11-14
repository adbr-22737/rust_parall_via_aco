#!/bin/bash

#SBATCH --job-name=pir_std_mmas_scoped
#SBATCH --nodes=1
#SBATCH --exclusive
#SBATCH --output=exp_pir_std_scoped.out
#SBATCH --error=exp_pir_std_scoped.err

srun hostname
srun nproc

for INSTANCE in eil51 kroA100 d198 lin318 
do

#serial first

for k in 0 1 2 3 4 5 6 7 8 9
do
srun ./rust_parall_via_aco_scoped ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > measurements/pir_std/scoped/pir_std_scoped_seq_${INSTANCE}_${k}.csv
done

# pir_std next

for t in 1 2 3 4 6 8 10 12 24 48 96
do
for k in 0 1 2 3 4 5 6 7 8 9
do
srun --ntasks=1 --cpus-per-task=${t} ./rust_parall_via_aco_scoped -p pir std $t ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > measurements/pir_std/scoped/pir_std_scoped_par-${t}_${INSTANCE}_${k}.csv
done
done

done

