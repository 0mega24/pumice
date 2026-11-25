. "${0%/*}/../fixtures/conda"
conda activate nosuch
echo "status $?"
show
conda info | sed "s|$HOME||"
conda
