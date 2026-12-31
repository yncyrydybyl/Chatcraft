from mautrix.util.async_db import Connection, UpgradeTable

upgrade_table = UpgradeTable()


@upgrade_table.register(description="Accounts and room links")
async def upgrade_v1(conn: Connection) -> None:
    await conn.execute(
        """CREATE TABLE bring_account (
            mxid          TEXT PRIMARY KEY,
            mail          TEXT NOT NULL,
            uuid          TEXT NOT NULL,
            public_uuid   TEXT NOT NULL,
            refresh_token TEXT NOT NULL,
            push_id       TEXT NOT NULL
        )"""
    )
    await conn.execute(
        """CREATE TABLE bring_room (
            room_id   TEXT PRIMARY KEY,
            list_uuid TEXT NOT NULL,
            list_name TEXT NOT NULL,
            owner     TEXT NOT NULL REFERENCES bring_account(mxid) ON DELETE CASCADE
        )"""
    )
