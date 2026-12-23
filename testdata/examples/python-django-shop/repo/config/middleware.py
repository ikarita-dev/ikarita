class SellerMiddleware:
    """Puts the seller of the address on each request."""

    def __init__(self, get_response):
        self.get_response = get_response
