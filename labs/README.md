# Checking an exact read over partial events

The programs model an owned input stream as a list of synthetic events. No real file descriptors, devices, host signals, sockets or other processes are touched. This is a Chapter 3 and 12 exercise, not a drop-in production reader. The toy assumes interrupt and would-block events carry no new bytes, and deliver EOF and payload as separate events.

```sh
python3 labs/partial_io.py > /tmp/apue-python.txt
rustc --edition=2021 labs/partial_io.rs -o /tmp/apue-lab
/tmp/apue-lab > /tmp/apue-rust.txt
diff -u /tmp/apue-python.txt /tmp/apue-rust.txt
```

Core cases: a positive chunk advances the cursor; interruption retains prior progress; would-block retains state for a later event rather than busy-looping; and EOF before the expected length records a distinct short-EOF outcome. The model reaches a terminal state on full completion or EOF. Bytes beyond the requested length are not tracked for later reads, so the toy is not a framing parser.

An independent oracle computes the payload prefix before the first EOF and then applies the requested length and last control event. It compares all sequences of length zero through six from five symbols and all targets zero through three, giving 78,124 comparisons. Test examples show a pending read, resumed completion and terminal short EOF.

## Edition and source map

W. Richard Stevens, *Advanced Programming in the UNIX Environment*, Addison-Wesley, first edition, June 30, 1992, ISBN 9780201563177 (0201563177). [Publisher record, ordered contents and author’s preface](https://www.informit.com/store/stevens-adv.-prog.-in-unixc-9780201563177). The publisher gives exact chapter numbers and section-topic order but not exact decimal subsection IDs. Original study headings therefore group topics in that order without claiming exact section correspondence. Summaries, bibliographic/prototype material, source listings, and published exercises are not reproduced. The guide covers 19 numbered chapters and not the reference appendices.

The 2005 and 2013 revisions are different editions: do not use their chapter numbers to locate the 1992 terminal, advanced I/O, daemon, printer, modem or PTY case studies. System V, BSD, STREAMS and device assumptions in the original are historical; consult the target system’s manual for current behavior.
