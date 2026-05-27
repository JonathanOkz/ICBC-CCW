# Test Vectors

These JSON files make the specs executable.

Rust tests read them and check that canonical bytes, hashes, signatures, and artifact metadata still match the documented behavior.

When a spec intentionally changes, update the implementation and the matching vectors together. A passing test suite should mean the prose spec, code, and checked-in vectors agree.
