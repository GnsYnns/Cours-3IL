FROM php:7.4-apache

# Bullseye est EOL : utiliser archive.debian.org
RUN printf 'deb http://archive.debian.org/debian bullseye main\ndeb http://archive.debian.org/debian bullseye-updates main\n' > /etc/apt/sources.list \
    && rm -f /etc/apt/sources.list.d/* \
    && echo 'Acquire::Check-Valid-Until "false";' > /etc/apt/apt.conf.d/99archive

RUN apt-get update && apt-get install -y \
    sqlite3 \
    libsqlite3-dev \
    socat \
    net-tools \
    && docker-php-ext-install pdo_sqlite \
    && rm -rf /var/lib/apt/lists/*

# PHP volontairement dangereux : RFI/LFI activés, uploads sans limite
RUN { \
    echo 'allow_url_fopen = On'; \
    echo 'allow_url_include = On'; \
    echo 'file_uploads = On'; \
    echo 'upload_max_filesize = 100M'; \
    echo 'post_max_size = 100M'; \
    echo 'display_errors = On'; \
    echo 'error_reporting = E_ALL'; \
    } > /usr/local/etc/php/conf.d/vulnerable.ini

# Utilisateurs faibles pour telnet (user:user, root:root)
RUN useradd -m -s /bin/bash user && echo 'user:user' | chpasswd \
    && echo 'root:root' | chpasswd

COPY www/ /var/www/html/
COPY init_db.php /var/www/init_db.php
RUN chown -R www-data:www-data /var/www/html

EXPOSE 80 23

CMD ["bash", "-c", "\
    mkdir -p /var/www/data && \
    php /var/www/init_db.php 2>/dev/null; \
    chmod -R 777 /var/www/data; \
    socat TCP-LISTEN:23,reuseaddr,fork EXEC:'/bin/login' & \
    apache2-foreground"]
