package fr.il3.pendu.dal;

import fr.il3.pendu.bo.User;
import java.sql.SQLException;
import java.util.Optional;

public interface UserDAO {
    Optional<User> findByUsernameAndPasswordHash(String username, String passwordHash) throws SQLException;
    Optional<User> findByUsername(String username) throws SQLException;
    User insert(String username, String passwordHash) throws SQLException;
}
