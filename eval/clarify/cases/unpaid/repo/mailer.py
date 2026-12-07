"""The shop's only notification channel: SMTP e-mail."""
import smtplib
from email.message import EmailMessage

import config


def send(to, subject, body):
    m = EmailMessage()
    m["From"], m["To"], m["Subject"] = config.SENDER, to, subject
    m.set_content(body)
    with smtplib.SMTP(config.SMTP_HOST) as s:
        s.send_message(m)
