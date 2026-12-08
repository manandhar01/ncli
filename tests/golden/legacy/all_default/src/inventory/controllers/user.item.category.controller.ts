import {
    Body,
    ClassSerializerInterceptor,
    Controller,
    Delete,
    Get,
    Param,
    Patch,
    Post,
    UnauthorizedException,
    UseInterceptors,
} from '@nestjs/common';
import { CommonParamDto } from '../../common/dtos/common.param.dto';
import { OwnershipScope } from '../../common/libraries/ownership.scope';
import { ProcessCommonFind } from '../../common/libraries/process.common.find';
import { OwnerAccessService } from '../../user/services/owner.access.service';
import { AddItemCategoryDto } from '../dtos/add.item.category.dto';
import { ItemCategoryFindDto } from '../dtos/item.category.find.dto';
import { ItemCategoryListFilterDto } from '../dtos/item.category.list.filter.dto';
import { ItemCategoryEntity } from '../entities/item.category.entity';
import { itemCategoryFindConfig } from '../libraries/item.category.find.config';
import { ProcessItemCategoryData } from '../libraries/process.item.category.data';
import { ProcessItemCategoryList } from '../libraries/process.item.category.list';
import { UserItemCategoryService } from '../services/user.item.category.service';

@Controller('user/item-categories')
export class UserItemCategoryController {
    constructor(
        private readonly userItemCategoryService: UserItemCategoryService,
        private readonly ownerAccessService: OwnerAccessService,
    ) {}

    @Post('search')
    async search(@Body() body: ItemCategoryListFilterDto) {
        const owner = await this.ownerAccessService.validateAccess();

        return new ProcessItemCategoryList(
            OwnershipScope.forOwner(owner),
        ).process(body);
    }

    @Post('find')
    async find(@Body() body: ItemCategoryFindDto) {
        const owner = await this.ownerAccessService.validateAccess();

        return new ProcessCommonFind(
            ItemCategoryEntity,
            itemCategoryFindConfig(OwnershipScope.forOwner(owner)),
        ).process(body);
    }

    @Post()
    async create(@Body() body: AddItemCategoryDto) {
        const owner = await this.ownerAccessService.validateAccess();

        return new ProcessItemCategoryData(
            OwnershipScope.forOwner(owner),
        ).process(body);
    }

    @UseInterceptors(ClassSerializerInterceptor)
    @Get(':id')
    async show(@Param() params: CommonParamDto) {
        const owner = await this.ownerAccessService.validateAccess();

        const record = await ItemCategoryEntity.first(params.id, {
            relations: [],
        });
        if (!OwnershipScope.forOwner(owner).owns(record))
            throw new UnauthorizedException();

        return record;
    }

    @Patch(':id/activate')
    @UseInterceptors(ClassSerializerInterceptor)
    async activate(@Param() params: CommonParamDto) {
        const owner = await this.ownerAccessService.validateAccess();

        return this.userItemCategoryService.updateActiveStatus(
            params.id,
            owner.id,
            true,
        );
    }

    @Patch(':id/deactivate')
    @UseInterceptors(ClassSerializerInterceptor)
    async deactivate(@Param() params: CommonParamDto) {
        const owner = await this.ownerAccessService.validateAccess();

        return this.userItemCategoryService.updateActiveStatus(
            params.id,
            owner.id,
            false,
        );
    }

    @UseInterceptors(ClassSerializerInterceptor)
    @Delete(':id')
    async remove(@Param() params: CommonParamDto) {
        const owner = await this.ownerAccessService.validateAccess();

        const record = await ItemCategoryEntity.first(params.id);
        if (!OwnershipScope.forOwner(owner).owns(record))
            throw new UnauthorizedException();

        return record.softDelete();
    }
}
