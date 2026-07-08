# Remove arquivo antigo
rm -rf ./assets/filmes.dat

# Copia arquivo de backup
cp ./assets/filmes.dat.bkp ./assets/filmes.dat

echo "Arquivo restaurado com sucesso."
