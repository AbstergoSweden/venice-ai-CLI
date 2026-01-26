# Upstream API references

Venice publishes:

- API reference docs: <https://docs.venice.ai/>
- Swagger/OpenAPI spec (YAML): <https://api.venice.ai/doc/api/swagger.yaml>

This repo does not vendor the full spec because some build environments restrict outbound network access.
Instead, we provide a reproducible sync script.

## Fetch the latest swagger spec

```bash
bash scripts/update_openapi.sh
```

Outputs:

- `docs/upstream/fetched_at.txt`

## API Reference

- [API Spec](https://docs.venice.ai/api-reference/api-spec)
- [Rate Limiting](https://docs.venice.ai/api-reference/rate-limiting)
- [Error Codes](https://docs.venice.ai/api-reference/error-codes)
- [Chat Completions](https://docs.venice.ai/api-reference/endpoint/chat/completions)
- [List Models](https://docs.venice.ai/api-reference/endpoint/models/list)
