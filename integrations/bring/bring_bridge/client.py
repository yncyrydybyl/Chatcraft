"""bring-api plus the two things it lacks: resuming a session and invitations.

The invitation endpoints come from the official web app (web.getbring.com) and match
RetrofitBringInvitationService in the Android app. See README.md.
"""

from __future__ import annotations

import json

from bring_api import Bring


class BringClient(Bring):
    async def resume(self, uuid: str, public_uuid: str, refresh_token: str) -> None:
        """Log in with a stored refresh token, so the password never has to be stored."""
        self.uuid, self.public_uuid = uuid, public_uuid
        self.headers["X-BRING-USER-UUID"] = uuid
        self.headers["X-BRING-PUBLIC-USER-UUID"] = public_uuid
        await self.retrieve_new_access_token(refresh_token)
        self._Bring__refresh_token = refresh_token
        # The rest is what Bring.login() does after authenticating.
        locale = (await self.get_user_account()).userLocale
        self.headers["X-BRING-COUNTRY"] = locale.country
        self.user_locale = self.map_user_language_to_locale(locale)
        await self.reload_user_list_settings()
        await self.reload_article_translations()

    async def pending_invitations(self) -> list[dict]:
        url = self.url / "v2/bringusers" / self.uuid / "invitations" % {"status": "pending"}
        return json.loads(await self._request("GET", url))["invitations"]

    async def invitation(self, uuid: str) -> dict:
        return json.loads(await self._request("GET", self.url / "v2/bringinvitations" / uuid))

    async def accept_invitation(self, uuid: str) -> None:
        url = self.url / "v2/bringinvitations" / uuid
        await self._request("PUT", url, data={"state": "ACCEPTED", "email": self.mail})
