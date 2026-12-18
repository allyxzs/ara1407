.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1407 demo
serve: build
	./bin/ara1407 serve
grafico: build
	./bin/ara1407 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1407 grafico /tmp/ara1407-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1407-grafico-check.svg
	./bin/ara1407 demo > /dev/null
	./bin/ara1407 plan exemplo/setup.json > /dev/null
clean:
	cargo clean
