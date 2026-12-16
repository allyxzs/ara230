.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara230 demo

grafico: build
	./bin/ara230 grafico assets/grafico.svg

serve: build
	./bin/ara230 serve

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara230 grafico /tmp/grafico-230.svg
	diff assets/grafico.svg /tmp/grafico-230.svg
	./bin/ara230 demo > /dev/null
	./bin/ara230 avaliar exemplo/negociacao-exemplo.json > /dev/null

clean:
	cargo clean
