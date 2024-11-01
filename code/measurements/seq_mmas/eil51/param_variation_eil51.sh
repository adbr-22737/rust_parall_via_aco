#!/bin/bash

echo "Script for parameter variation on TSPLIB instance 'eil51'"
echo "  usage: bash param_variation_eil51.sh [CODE_FOLDER]"
echo "         if CODE_FOLDER is not specified a default of '../../..' is assumed"
echo ""

if [ $# -ge 2 ]; then
CODE_FOLDER=$1
else
CODE_FOLDER="../../.."
fi

eil51=$CODE_FOLDER/../../TSPLIB/supported_tsp/eil51.tsp
EXEC=$CODE_FOLDER/rust_parall_via_aco

iter=1000
alpha=1.0
beta=2.0
nants=51
scheduleidx=0
evap=0.9
ncandidates=20
callback=true
early=0

cd $CODE_FOLDER/measurements/seq_mmas/eil51

# echo "Variation of 'evaporation'"

# if [ ! -d evap ]; then 
# mkdir evap
# fi

# for e in 0.7 0.75 0.8 0.85 0.9 0.95 0.98 0.99
# do 
# for k in 0 1 2 3 4
# do
# FILE=evap/eil51_e-${e}_${k}.csv
# if [ -f $FILE ];then
# echo "$FILE already exists"
# else
# echo "$EXEC -i $iter -a $alpha -b $beta -n $nants -s $scheduleidx -e $e -l $ncandidates -c $callback -q $early $eil51 > $FILE"
# $EXEC -i $iter -a $alpha -b $beta -n $nants -s $scheduleidx -e $e -l $ncandidates -c $callback -q $early $eil51 > $FILE
# fi
# done
# done

# echo ""

# echo "Variation of ncandidates"

# if [ ! -d ncandidates ]; then 
# mkdir ncandidates
# fi

# for n in 2 4 8 16 32 51
# do 
# for k in 0 1 2 3 4
# do
# FILE=ncandidates/eil51_candidates-${n}_${k}.csv
# if [ -f $FILE ];then
# echo "$FILE already exists"
# else
# echo "$EXEC -i $iter -a $alpha -b $beta -n $nants -s $scheduleidx -e $evap -l $n -c $callback -q $early $eil51 > $FILE"
# $EXEC -i $iter -a $alpha -b $beta -n $nants -s $scheduleidx -e $evap -l $n -c $callback -q $early $eil51 > $FILE
# fi
# done
# done

# echo ""

# echo "Variation of nants"

# if [ ! -d nants ]; then 
# mkdir nants
# fi

# for n in 2 4 8 16 32 51
# do 
# for k in 0 1 2 3 4
# do
# FILE=nants/eil51_ants-${n}_${k}.csv
# if [ -f $FILE ];then
# echo "$FILE already exists"
# else
# echo "$EXEC -i $iter -a $alpha -b $beta -n $n -s $scheduleidx -e $evap -l $ncandidates -c $callback -q $early $eil51 > $FILE"
# $EXEC -i $iter -a $alpha -b $beta -n $n -s $scheduleidx -e $evap -l $ncandidates -c $callback -q $early $eil51 > $FILE
# fi
# done
# done

# echo ""

# echo "Variation of alpha"

# if [ ! -d alpha ]; then 
# mkdir alpha
# fi

# for a in 0.5 0.75 1.0 1.25 1.5 1.75 2.0
# do 
# for k in 0 1 2 3 4
# do
# FILE=alpha/eil51_a-${a}_${k}.csv
# if [ -f $FILE ];then
# echo "$FILE already exists"
# else
# echo "$EXEC -i $iter -a $a -b $beta -n $nants -s $scheduleidx -e $evap -l $ncandidates -c $callback -q $early $eil51 > $FILE"
# $EXEC -i $iter -a $a -b $beta -n $nants -s $scheduleidx -e $evap -l $ncandidates -c $callback -q $early $eil51 > $FILE
# fi
# done
# done

# echo ""

echo "Variation of beta"

if [ ! -d beta ]; then 
mkdir beta
fi

for b in 0.5 1.0 1.33 1.67 2.0 2.5 3.0
do 
for k in 0 1 2 3 4
do
FILE=beta/eil51_b-${b}_${k}.csv
if [ -f $FILE ];then
echo "$FILE already exists"
else
echo "$EXEC -i $iter -a $alpha -b $b -n $nants -s $scheduleidx -e $evap -l $ncandidates -c $callback -q $early $eil51 > $FILE"
$EXEC -i $iter -a $alpha -b $b -n $nants -s $scheduleidx -e $evap -l $ncandidates -c $callback -q $early $eil51 > $FILE
fi
done
done

echo ""