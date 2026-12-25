// Package mocknotify has a sender for the tests.
package mocknotify

// Sender keeps each message.
type Sender struct{ Sent []string }

// Send keeps the message.
func (s *Sender) Send(to, text string) error {
	s.Sent = append(s.Sent, text)
	return nil
}
