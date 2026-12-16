# ARA 991 — História Contrafactual
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara991 demo

grafico: build
	./bin/ara991 grafico assets/grafico.svg

serve: build
	./bin/ara991 serve

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara991 grafico /tmp/grafico-991.svg
	diff assets/grafico.svg /tmp/grafico-991.svg
	./bin/ara991 demo > /dev/null
	./bin/ara991 analisar exemplo/cenario.json > /dev/null

clean:
	cargo clean
