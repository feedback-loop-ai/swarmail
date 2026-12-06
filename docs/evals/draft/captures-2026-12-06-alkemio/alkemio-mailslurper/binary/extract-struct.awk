# Print one top-level DWARF structure type, with its members, from `readelf --debug-dump=info -W`.
# Usage: readelf --debug-dump=info -W BINARY | awk -v want=TYPE_NAME -f extract-struct.awk
/^ <1>/ { on = 0; hold = $0; pending = 1; next }
pending { pending = 0; n = $0; sub(/^.*\(string\) /, "", n); if (n == want && hold ~ /DW_TAG_structure_type/) { on = 1; print hold } }
on { print }
