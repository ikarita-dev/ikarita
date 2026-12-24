from app.models import Agent, Ticket


def read(session, ticket_id):
    return session.get(Ticket, ticket_id)


def all_agents():
    return [Agent()]
