#!/bin/bash

#SBATCH --job-name=paramvariationseqmmas
#SBATCH --nodes=1
#SBATCH --ntasks=1
#SBATCH --cpus-per-task=1
#SBATCH --output=experiments.out
#SBATCH --error=experiments.err

srun hostname
srun nproc

srun bash gen_data_and_vis.sh
