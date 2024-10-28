#!/bin/bash

echo "Script for parameter variation on TSPLIB instance 'ulysses16'"
echo "  usage: bash param_variation_ulysses16.sh [CODE_FOLDER]"
echo "         if CODE_FOLDER is not specified a default of '../../..' is assumed"
echo ""

if [ $# -ge 2 ]; then
CODE_FOLDER=$1
else
CODE_FOLDER="../../.."
fi

ULYSSES16=$CODE_FOLDER/../../TSPLIB/supported_tsp/ulysses16.tsp
EXEC=$CODE_FOLDER/rust_parall_via_aco

iter=10000
alpha=2.0
beta=1.0
nants=16
scheduleidx=0
evap=0.9
ncandidates=16
callback=true
early=0

cd $CODE_FOLDER/measurements/seq_mmas/ulysses16

echo "Variation of 'evaporation'"

if [ ! -d evap ]; then 
mkdir evap
fi

for e in 0.7 0.75 0.8 0.85 0.9 0.95 0.98 0.99
do 
for k in 0 1 2 3 4
do
FILE=evap/ulysses16_e-${e}_${k}.csv
if [ -f $FILE ];then
echo "$FILE already exists"
else
echo "$EXEC -i $iter -a $alpha -b $beta -n $nants -s $scheduleidx -e $e -l $ncandidates -c $callback -q $early $ULYSSES16 > $FILE"
$EXEC -i $iter -a $alpha -b $beta -n $nants -s $scheduleidx -e $e -l $ncandidates -c $callback -q $early $ULYSSES16 > $FILE
fi
done
done

echo ""

echo "Variation of ncandidates"

if [ ! -d ncandidates ]; then 
mkdir ncandidates
fi

for n in 1 2 4 8 16
do 
for k in 0 1 2 3 4
do
FILE=ncandidates/ulysses16_candidates-${n}_${k}.csv
if [ -f $FILE ];then
echo "$FILE already exists"
else
echo "$EXEC -i $iter -a $alpha -b $beta -n $nants -s $scheduleidx -e $evap -l $n -c $callback -q $early $ULYSSES16 > $FILE"
$EXEC -i $iter -a $alpha -b $beta -n $nants -s $scheduleidx -e $evap -l $n -c $callback -q $early $ULYSSES16 > $FILE
fi
done
done

echo ""

echo "Variation of nants"

if [ ! -d nants ]; then 
mkdir nants
fi

for n in 1 2 4 8 16
do 
for k in 0 1 2 3 4
do
FILE=nants/ulysses16_ants-${n}_${k}.csv
if [ -f $FILE ];then
echo "$FILE already exists"
else
echo "$EXEC -i $iter -a $alpha -b $beta -n $n -s $scheduleidx -e $evap -l $ncandidates -c $callback -q $early $ULYSSES16 > $FILE"
$EXEC -i $iter -a $alpha -b $beta -n $n -s $scheduleidx -e $evap -l $ncandidates -c $callback -q $early $ULYSSES16 > $FILE
fi
done
done

echo ""

echo "Variation of alpha"

if [ ! -d alpha ]; then 
mkdir alpha
fi

for a in 0.5 0.75 1.0 1.25 1.5 1.75 2.0 2.5 3.0
do 
for k in 0 1 2 3 4
do
FILE=alpha/ulysses16_a-${a}_${k}.csv
if [ -f $FILE ];then
echo "$FILE already exists"
else
echo "$EXEC -i $iter -a $a -b $beta -n $nants -s $scheduleidx -e $evap -l $ncandidates -c $callback -q $early $ULYSSES16 > $FILE"
$EXEC -i $iter -a $a -b $beta -n $nants -s $scheduleidx -e $evap -l $ncandidates -c $callback -q $early $ULYSSES16 > $FILE
fi
done
done

echo ""

echo "Variation of beta"

if [ ! -d beta ]; then 
mkdir beta
fi

for b in 0.5 0.75 1.0 1.25 1.5 1.75 2.0 2.5 3.0
do 
for k in 0 1 2 3 4
do
FILE=beta/ulysses16_b-${b}_${k}.csv
if [ -f $FILE ];then
echo "$FILE already exists"
else
echo "$EXEC -i $iter -a $alpha -b $b -n $nants -s $scheduleidx -e $evap -l $ncandidates -c $callback -q $early $ULYSSES16 > $FILE"
$EXEC -i $iter -a $alpha -b $b -n $nants -s $scheduleidx -e $evap -l $ncandidates -c $callback -q $early $ULYSSES16 > $FILE
fi
done
done

echo ""