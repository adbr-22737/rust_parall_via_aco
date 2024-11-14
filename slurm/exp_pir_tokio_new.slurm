#!/bin/bash

#SBATCH --job-name=pir_tokio_mmas
#SBATCH --nodes=1
#SBATCH --exclusive
#SBATCH --output=exp_pir_tokio_new.out
#SBATCH --error=exp_pir_tokio_new.err

srun hostname
srun nproc

for INSTANCE in eil51
do

#serial first

for k in 0 1 2 3 4 5 6 7 8 9
do
srun ./rust_parall_via_aco ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > test2_tokio_ant10/pir_tokio_seq_${INSTANCE}_${k}.csv
done

# pir_std next

for t in 1 2 4 6 8 10 12 16 18 24 26 32 34 40 42 48
do
for k in 0 1 2 3 4 5 6 7 8 9
do
srun --ntasks=1 --cpus-per-task=${t} --threads-per-core=1 ./rust_parall_via_aco -p pir tokio $t ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > test2_tokio_ant10/pir_tokio_par-${t}_${INSTANCE}_${k}.csv
done
done

done

