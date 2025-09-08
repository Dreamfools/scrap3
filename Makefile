
.PHONY: fix
fix:
	cargo lclippy --workspace --fix --allow-dirty --exclude=palettevec

.PHONY: fix
watch:
	cargo watch -x "lclippy --workspace --exclude=palettevec"