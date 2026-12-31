package mail

import "io"

// Letter writes one letter.
func Letter(w io.Writer) { io.WriteString(w, "seeds") }
