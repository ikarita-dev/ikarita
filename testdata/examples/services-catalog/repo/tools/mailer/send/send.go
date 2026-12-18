// Package send sends the daily mail.
package send

import (
	"os"

	"github.com/sendgrid/sendgrid-go"
)

// Daily sends the daily mail.
func Daily() {
	client := sendgrid.NewSendClient(os.Getenv("SENDGRID_API_KEY"))
	_ = client
}
