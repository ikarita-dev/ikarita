# Draws a card around a note.
module CardsHelper
  # The block has no name.
  def card(note, &)
    tag.div class: "card", id: "note-#{note.id}", &
  rescue StandardError => error
    Sentry.capture_exception(error)
    tag.div "This note cannot be shown."
  end
end
