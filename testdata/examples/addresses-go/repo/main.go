// Command pay takes payments and sends the receipts.
package main

import (
	"fmt"
	"net/http"
	"strings"

	"example.com/pay/weather"
)

const baseURL = "https://api.postmarkapp.com"

func main() {
	_, _ = http.Get("https://api.stripe.com/v1/charges")
	request, _ := http.NewRequest("POST", baseURL+"/email", strings.NewReader("{}"))
	_ = request
	host := "eu.acme-pay.dev"
	_, _ = http.Get(fmt.Sprintf("https://%s/x", host))
	_ = weather.New()
}
