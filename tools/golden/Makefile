# Builds the golden-vector generator against G4KLX MMDVMHost at a pinned commit.
SHA  = 348d65ac138162287d5987a1c2d2d09be1cb081b
BASE = https://raw.githubusercontent.com/g4klx/MMDVMHost/$(SHA)
FILES = CRC.h CRC.cpp Golay24128.h Golay24128.cpp YSFConvolution.h YSFConvolution.cpp \
        YSFFICH.h YSFFICH.cpp YSFPayload.h YSFPayload.cpp YSFDefines.h AMBEFEC.h AMBEFEC.cpp \
        Hamming.h Hamming.cpp Utils.h Utils.cpp Defines.h
SRCS = golden.cpp src/CRC.cpp src/Golay24128.cpp src/YSFConvolution.cpp src/YSFFICH.cpp \
       src/AMBEFEC.cpp src/Hamming.cpp src/Utils.cpp

.PHONY: fetch fixtures clean
golden: golden.cpp src/.fetched
	c++ -std=c++17 -O1 -I stubs -I src $(SRCS) -o golden

src/.fetched:
	$(MAKE) fetch

fetch:
	mkdir -p src
	for f in $(FILES); do curl -fsSL $(BASE)/$$f -o src/$$f || exit 1; done
	touch src/.fetched

fixtures: golden
	./golden ../../tests/fixtures

clean:
	rm -rf src golden
