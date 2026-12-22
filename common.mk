.PHONY: data

SDP = sdp/sdp
SLC = slc/slc
SSC = ssc/ssc

DATAFILE = datafile.sdf
DATADIR = datadir

LANTXT = $(wildcard language/*.txt)
LANFILES = $(patsubst language/%.txt,$(DATADIR)/%.LAN, $(LANTXT))

SCRIPTSRC = $(wildcard $(DATADIR)/*.SRC)
SCRIPTRUN = $(SCRIPTSRC:.SRC=.RUN)

DATAEXT = DAT DDD JPG MUS OGG PCX SRC SRF TXT
DATADEP = $(foreach ext,$(DATAEXT),$(wildcard $(DATADIR)/*.$(ext))) $(LANFILES) $(SCRIPTRUN)

data: $(DATAFILE)

clean:
	rm -rf $(TARGET) $(TARGET).exe $(TARGET)-asan $(DATAFILE) $(LANFILES) $(SCRIPTRUN) resource.res tests/output

# TBD: ssc should compile only things that changed since last build
$(DATAFILE): $(DATADEP) | $(SDP)
	$(SDP) -p -n -i $(DATADIR) -o $(DATAFILE)

$(DATADIR)/%.LAN: language/%.txt | $(SLC)
	$(SLC) --to-lan $< -o $@

# ssc compiles all scripts in one run, so this is a grouped target (&:).  With a
# plain rule, make -j would start one ssc per .RUN file and they would overwrite
# each other's output, leaving corrupt scripts that crash the game.
$(SCRIPTRUN) &: $(SCRIPTSRC) $(DATADIR)/DEFINE.TXT $(SSC)
	$(SSC) -c -i $(DATADIR)

$(SDP): sdp/main.c
	$(MAKE) -C sdp

$(SLC): slc/main.c
	$(MAKE) -C slc

$(SSC): $(wildcard ssc/*.c ssc/*.h)
	$(MAKE) -C ssc

# Tests (see tests/README.md).  The smoke tests need xvfb-run.
test: test-tools test-smoke
.PHONY: test

test-tools: $(DATAFILE)
	tests/test_scripts.sh
	tests/test_datatools.sh
.PHONY: test-tools

test-smoke: $(TARGET) $(DATAFILE)
	tests/test_smoke.sh
.PHONY: test-smoke
