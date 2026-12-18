// Package weather reads the forecast.
package weather

// Client reads the forecast from a base address.
type Client struct {
	BaseURL string
}

// New gives a client of the forecast.
func New() *Client {
	client := &Client{BaseURL: "https://api.weather.gov"}
	return client
}
