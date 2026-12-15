# ARA 722 — Refatoração Assistida
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara722 demo

grafico: build
	./bin/ara722 grafico assets/grafico.svg

serve: build
	./bin/ara722 serve

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara722 grafico /tmp/ara722-grafico-check.svg
	diff assets/grafico.svg /tmp/ara722-grafico-check.svg
	./bin/ara722 demo > /dev/null

clean:
	cargo clean
