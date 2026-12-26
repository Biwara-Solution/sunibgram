# Infrastructure — 2026-12-26 00:39

> **Generated** 2026-12-26 00:39 local · 2026-12-25T17:39Z
> **Commit** b9bb4692 on `development` · passes 2 and 3 on the fixed working tree
> **Scope** all domains · **Skill** superreview

## I-01 The app container sets no open-file limit, and each live connection needs one

high · S · plausible · debt · pass 1 · **fixed**
- Fingerprint: `I1:docker-compose.yml:services.app.ulimits`
- Fix: ulimits nofile 65536

## I-02 After a new migration the previous version refuses to start

medium · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `I7:backend/src/platform/db.rs:migrate`
- Fix: ignore_missing, a rule, and update and go back in the guide

## I-04 The second server does not work with the shipped compose file

medium · S · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `I6:docker-compose.yml:services.app`
- Fix: variables and steps in the guide

## I-05 The sender must be the SMTP user name

medium · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `I11:backend/src/platform/mail.rs:from`
- Fix: optional SMTP_FROM, checked at the start

## I-06 TRUSTED_PROXIES as written does not fit a web server on the same machine

medium · S · plausible · drift · pass 1 · **fixed**
- Fingerprint: `I11:docs/GOING_LIVE.md:TRUSTED_PROXIES`
- Fix: fixed subnet in compose, value in the guide

## I-09 A release built as the guide says has no GIFs

medium · S · confirmed · drift · pass 2 · **fixed**
- Fingerprint: `I11:docs/GOING_LIVE.md:PUBLIC_KLIPY_API_KEY`
- Fix: give the key where the image is built

## I-03 A release is built on the live server and leaves no named image

medium · M · confirmed · debt · pass 1 · **fixed**
- Fingerprint: `I7:docker-compose.yml:services.app.build`
- Fix: image name with a version in compose, steps in the guide

## I-07 Mistyped DB_SSLMODE, HOST and secrets are accepted silently

low · S · confirmed · defect · pass 1 · **fixed**
- Fingerprint: `I11:backend/src/platform/config.rs:Config::from_env`
- Fix: refuse at the start

## I-08 PORT and REDIS_PASSWORD break the compose setup

low · S · confirmed · drift · pass 1 · **fixed**
- Fingerprint: `I11:docker-compose.yml:PORT`
- Fix: remove PORT, let Redis take the password
