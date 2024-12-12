#!/bin/bash

#SBATCH --job-name=perf_cellular_all
#SBATCH --output=perf_cellular_all.out
#SBATCH --error=perf_cellular_all.err
#SBATCH --nodes=1
#SBATCH --exclusive
#SBATCH --partition=parcio 
#SBATCH --constraint=epyc4


srun hostname
srun nproc

METHOD=cellular

TO_RECORD=branches,branch-misses,cache-misses,cache-references,cycles,instructions,stalled-cycles-backend,stalled-cycles-frontend,context-switches,cpu-migrations,cpu-clock,page-faults,task-clock,duration_time,user_time,system_time

# first try: always using 60 ants
for ALGO in ssp-checked ssp-unchecked-simple ssp-unchecked
do

for INSTANCE in eil51 kroA100 d198 lin318
do

mkdir -p perf/${METHOD}/${INSTANCE}/${ALGO}

for t in 0 1 2 3 4 5 6 10 12 15 20
do
# because srun option --cpus-per-task needs value > 0
if [ $t == 0 ]; then
CPUS_PER_TASK=1
else 
CPUS_PER_TASK=$t
fi

for k in 0 1 2 3 4 5 6 7 8 9
do
srun --ntasks=1 --cpus-per-task=${CPUS_PER_TASK} --threads-per-core=1 perf stat -e $TO_RECORD -o perf/${METHOD}/${INSTANCE}/${ALGO}/perf_${METHOD}_${ALGO}_par-${t}_${INSTANCE}_${k}.out ./rust_parall_via_aco -n 60 -p $METHOD $ALGO $t ../../TSPLIB/supported_tsp/${INSTANCE}.tsp > perf/${METHOD}/${INSTANCE}/${ALGO}/bench_${METHOD}_${ALGO}_par-${t}_${INSTANCE}_${k}.csv
done
done

done

done

