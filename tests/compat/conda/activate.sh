. "${0%/*}/../fixtures/conda"
show
conda activate
show
echo "path=$(echo "$PATH" | sed "s|$HOME||g" | cut -d: -f1-2)"
conda deactivate
show
